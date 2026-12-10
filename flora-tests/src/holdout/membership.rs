//! Holdout: membership authority must fail closed after removal.
//!
//! Contract source: `zitadel-iam` evidence 07/14 (tenant authorization derives
//! from the verified membership, not from a still-valid session alone).

use axum::Router;
use axum::http::StatusCode;
use flora_api::routes::auth::create_auth_router;
use flora_api::routes::tasks::create_tasks_router;
use flora_core::models::Permission;
use flora_core::repositories::PgMembershipRepository;
use flora_core::traits::MembershipRepository;
use serde_json::json;

use super::support::{db_state, request_json, seed_tenant};

/// Removing the membership must invalidate session-derived authority: refresh
/// must not mint a fresh token for a non-member.
#[tokio::test]
#[ignore = "holdout + requires Postgres: refresh only checks the session row, not membership"]
async fn holdout_membership_removed_refresh_rejected() -> anyhow::Result<()> {
    let (state, config) = db_state().await?;
    let tenant = seed_tenant(&state, &config, "member-removed", &[]).await?;
    PgMembershipRepository::new((*state.db_pool).clone())
        .delete(tenant.user.id, tenant.org.id)
        .await?;

    let router = Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);
    let (status, _) = request_json(
        router,
        "POST",
        "/auth/refresh",
        None,
        Some(json!({ "session_token": tenant.token })),
    )
    .await?;

    anyhow::ensure!(
        status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN,
        "refresh after membership removal must be rejected, got {status}"
    );
    Ok(())
}

/// Tenant-scoped routes already re-check membership per request; this documents
/// that a removed member cannot list tasks with the old session token.
#[tokio::test]
#[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
async fn holdout_membership_removed_task_list_forbidden() -> anyhow::Result<()> {
    let (state, config) = db_state().await?;
    let tenant = seed_tenant(
        &state,
        &config,
        "member-removed-tasks",
        &[Permission::TaskRead],
    )
    .await?;
    PgMembershipRepository::new((*state.db_pool).clone())
        .delete(tenant.user.id, tenant.org.id)
        .await?;

    let router = Router::new()
        .nest("/api/v1/tasks", create_tasks_router())
        .with_state(state);
    let (status, _) =
        request_json(router, "GET", "/api/v1/tasks", Some(&tenant.token), None).await?;

    anyhow::ensure!(
        status == StatusCode::FORBIDDEN || status == StatusCode::UNAUTHORIZED,
        "task list after membership removal must be rejected, got {status}"
    );
    Ok(())
}
