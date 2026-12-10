//! Holdout: cross-tenant isolation on HTTP, WebSocket authority and the RBAC cache.
//!
//! Contract source: `zitadel-iam` decision Z05/Z08 and evidence 14 §7.7/§8.5
//! (A must never read B in list, search, object, WebSocket, job or cache).

use axum::Router;
use axum::http::StatusCode;
use flora_api::routes::search::create_search_router;
use flora_api::routes::tasks::create_tasks_router;
use flora_api::routes::websocket::verify_ws_session;
use flora_api::routes::workspace::create_workspace_router;
use flora_core::models::{Permission, Task, Workspace};
use flora_core::repositories::{PgMembershipRepository, PgTaskRepository, PgWorkspaceRepository};
use flora_core::traits::{MembershipRepository, TaskRepository, WorkspaceRepository};
use uuid::Uuid;

use super::support::{db_state, seed_tenant};

fn api_router(state: flora_api::state::AppState) -> Router {
    Router::new()
        .nest("/api/v1/tasks", create_tasks_router())
        .nest("/api/v1/workspaces", create_workspace_router())
        .nest("/api/v1/search", create_search_router())
        .with_state(state)
}

/// A object owned by organization B must not be readable with a session scoped
/// to organization A, even when the UUID is known.
#[tokio::test]
#[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
async fn holdout_tenant_cross_org_object_access_denied() -> anyhow::Result<()> {
    let (state, config) = db_state().await?;
    let a = seed_tenant(
        &state,
        &config,
        "cross-a",
        &[Permission::TaskRead, Permission::WorkspaceRead],
    )
    .await?;
    let b = seed_tenant(&state, &config, "cross-b", &[Permission::TaskRead]).await?;
    let pool = (*state.db_pool).clone();
    let workspace_b = PgWorkspaceRepository::new(pool.clone())
        .create(Workspace::new(b.org.id, "Holdout B workspace", None))
        .await?;
    let task_b = PgTaskRepository::new(pool)
        .create(Task::new(
            workspace_b.id,
            b.org.id,
            b.user.id,
            "holdout-secret-task",
        ))
        .await?;
    let router = api_router(state);

    let (status, body) = super::support::request_json(
        router.clone(),
        "GET",
        &format!("/api/v1/tasks/{}", task_b.id),
        Some(&a.token),
        None,
    )
    .await?;
    anyhow::ensure!(
        status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
        "cross-org task read must be denied, got {status}: {body}"
    );
    anyhow::ensure!(
        !body.to_string().contains("holdout-secret-task"),
        "cross-org task body leaked: {body}"
    );

    let (status, body) = super::support::request_json(
        router,
        "GET",
        &format!("/api/v1/workspaces/{}", workspace_b.id),
        Some(&a.token),
        None,
    )
    .await?;
    anyhow::ensure!(
        status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
        "cross-org workspace read must be denied, got {status}: {body}"
    );
    Ok(())
}

/// Lists and Postgres FTS search must never include rows from another tenant.
#[tokio::test]
#[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
async fn holdout_tenant_lists_and_search_scoped_to_session_org() -> anyhow::Result<()> {
    let (state, config) = db_state().await?;
    let a = seed_tenant(
        &state,
        &config,
        "scoped-a",
        &[Permission::TaskRead, Permission::WorkspaceRead],
    )
    .await?;
    let b = seed_tenant(&state, &config, "scoped-b", &[Permission::TaskRead]).await?;
    let pool = (*state.db_pool).clone();
    let workspace_b = PgWorkspaceRepository::new(pool.clone())
        .create(Workspace::new(b.org.id, "Holdout scoped B", None))
        .await?;
    let marker = format!("zitadelholdout{}", Uuid::now_v7().simple());
    let task_b = PgTaskRepository::new(pool)
        .create(Task::new(workspace_b.id, b.org.id, b.user.id, &marker))
        .await?;
    let router = api_router(state);

    let (status, body) = super::support::request_json(
        router.clone(),
        "GET",
        "/api/v1/workspaces",
        Some(&a.token),
        None,
    )
    .await?;
    anyhow::ensure!(status == StatusCode::OK, "workspace list failed: {status}");
    anyhow::ensure!(
        !body.to_string().contains(&workspace_b.id.to_string()),
        "workspace list leaked org B: {body}"
    );

    let (status, body) = super::support::request_json(
        router,
        "GET",
        &format!("/api/v1/search?q={marker}"),
        Some(&a.token),
        None,
    )
    .await?;
    anyhow::ensure!(status == StatusCode::OK, "search failed: {status}");
    anyhow::ensure!(
        !body.to_string().contains(&task_b.id.to_string()),
        "search leaked org B task: {body}"
    );
    Ok(())
}

/// A WebSocket session revalidation must compare the socket organization with
/// the one in the DB session authority, not just trust the JWT claims.
#[tokio::test]
#[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
async fn holdout_tenant_ws_session_org_mismatch_rejected() -> anyhow::Result<()> {
    let (state, config) = db_state().await?;
    let a = seed_tenant(&state, &config, "ws-a", &[]).await?;
    let b = seed_tenant(&state, &config, "ws-b", &[]).await?;

    verify_ws_session(&a.token, &state, a.user.id, a.org.id)
        .await
        .map_err(|status| anyhow::anyhow!("valid own-org socket rejected: {status}"))?;
    let cross = verify_ws_session(&a.token, &state, a.user.id, b.org.id).await;
    anyhow::ensure!(
        cross == Err(StatusCode::UNAUTHORIZED),
        "cross-org WS session must be 401, got {cross:?}"
    );
    Ok(())
}

/// A role cached while serving organization B must never authorize org A, and
/// the schema must reject a membership pointing at another org's role.
#[tokio::test]
#[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
async fn holdout_tenant_role_cache_never_crosses_org() -> anyhow::Result<()> {
    let (state, config) = db_state().await?;
    let a = seed_tenant(&state, &config, "cache-a", &[]).await?;
    let b = seed_tenant(&state, &config, "cache-b", &[Permission::TaskRead]).await?;

    let cached_for_b = state
        .rbac_service
        .has_permission(&b.user, b.org.id, "task:read")
        .await?;
    anyhow::ensure!(cached_for_b, "seed B lost task:read");

    let cross_org = state
        .rbac_service
        .has_permission(&a.user, a.org.id, "task:read")
        .await?;
    anyhow::ensure!(!cross_org, "role cached for org B authorized org A");

    let foreign_role = PgMembershipRepository::new((*state.db_pool).clone())
        .update_role(a.user.id, a.org.id, b.role.id)
        .await;
    anyhow::ensure!(
        foreign_role.is_err(),
        "membership must not reference a role from another organization"
    );
    Ok(())
}
