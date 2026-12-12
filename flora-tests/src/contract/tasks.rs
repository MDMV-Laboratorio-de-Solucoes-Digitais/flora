//! DB-gated contract tests for task endpoints (cycle 044).
//! Replaces the previous `Ok(())` stubs with real assertions on the Axum router
//! backed by disposable PostgreSQL 18 (the `db-tests` CI leg).
#[cfg(test)]
mod db {
    use axum::{
        body::Body,
        http::{HeaderMap, Request, StatusCode},
    };
    use chrono::{Duration, Utc};
    use flora_api::routes::tasks::create_tasks_router;
    use flora_api::state::AppState;
    use flora_api::tenant::{ensure_user_in_org_in_tx, ensure_workspace_in_org_in_tx};
    use flora_core::config::Config;
    use flora_core::error::Error;
    use flora_core::migrations::run_migrations;
    use flora_core::models::{Membership, Organization, Role, Session, Task, User, Workspace};
    use flora_core::repositories::{
        PgMembershipRepository, PgOrganizationRepository, PgRoleRepository, PgSessionRepository,
        PgTaskRepository, PgUserRepository, PgWorkspaceRepository,
    };
    use flora_core::rls::begin_tenant;
    use flora_core::traits::{
        MembershipRepository, OrganizationRepository, RoleRepository, SessionRepository,
        UserRepository, WorkspaceRepository,
    };
    use flora_core::utils::jwt::{FloraClaims, encode_token};
    use serde_json::{Value, json};
    use sqlx::{PgConnection, PgPool};
    use tower::ServiceExt;
    use uuid::Uuid;

    use super::super::auth::make_test_state;

    struct Seed {
        user_id: String,
        workspace_id: String,
        org_id: Uuid,
        token: String,
    }

    async fn db_state() -> anyhow::Result<Option<(AppState, Config)>> {
        let Some(url) = std::env::var("FLORA_DATABASE__POSTGRES_URL")
            .ok()
            .or_else(|| std::env::var("DATABASE_URL").ok())
        else {
            anyhow::bail!(
                "FLORA_DATABASE__POSTGRES_URL/DATABASE_URL required for DB contract tests"
            );
        };
        let pool = PgPool::connect(&url).await?;
        run_migrations(&pool).await?;
        let config = Config::default();
        Ok(Some((make_test_state(pool, &config), config)))
    }

    async fn seed_member(state: &AppState, config: &Config) -> anyhow::Result<Seed> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user = PgUserRepository::new((*state.db_pool).clone())
            .create(User::new(&format!("task-{uniq}@example.test"), "Task User"))
            .await?;
        let org = PgOrganizationRepository::new((*state.db_pool).clone())
            .create(Organization::new(
                &format!("TaskOrg {uniq}"),
                &format!("taskorg-{uniq}"),
            ))
            .await?;
        let mut role = Role::new(org.id, "Owner");
        role.permissions = json!(["*"]);
        let role = PgRoleRepository::new((*state.db_pool).clone())
            .create(role)
            .await?;
        let _m = PgMembershipRepository::new((*state.db_pool).clone())
            .create(Membership::new(user.id, org.id, role.id))
            .await?;
        let ws = PgWorkspaceRepository::new((*state.db_pool).clone())
            .create(Workspace::new(org.id, &format!("WS {uniq}"), None))
            .await?;
        let jti = format!("jti-{}", Uuid::now_v7());
        let now = Utc::now();
        let _s = PgSessionRepository::new((*state.db_pool).clone())
            .create(Session {
                id: Uuid::now_v7(),
                user_id: user.id,
                organization_id: org.id,
                jti: jti.clone(),
                refresh_token_id: None,
                id_token_hint: None,
                client_ip: None,
                user_agent: None,
                expires_at: now + Duration::seconds(3600),
                last_activity_at: now,
                is_active: true,
                created_at: now,
                updated_at: now,
            })
            .await?;
        let token = encode_token(
            &FloraClaims::new(
                user.id,
                jti,
                org.id,
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        // The org id anchors the tenant GUC in the DB contracts below.
        Ok(Seed {
            user_id: user.id.to_string(),
            workspace_id: ws.id.to_string(),
            org_id: org.id,
            token,
        })
    }

    /// Seeds a read-only Viewer in an existing org (cycle 177).
    async fn seed_viewer(
        state: &AppState,
        config: &Config,
        org_id: Uuid,
    ) -> anyhow::Result<String> {
        seed_actor_with_permissions(state, config, org_id, json!(["task:read"]))
            .await
            .map(|(_, token)| token)
    }

    /// Seeds an actor in an existing org with the given role permissions (177).
    async fn seed_actor_with_permissions(
        state: &AppState,
        config: &Config,
        org_id: Uuid,
        permissions: Value,
    ) -> anyhow::Result<(Uuid, String)> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user = PgUserRepository::new((*state.db_pool).clone())
            .create(User::new(
                &format!("task-viewer-{uniq}@example.test"),
                "Task Viewer",
            ))
            .await?;
        let mut role = Role::new(org_id, "Viewer");
        role.permissions = permissions;
        let role = PgRoleRepository::new((*state.db_pool).clone())
            .create(role)
            .await?;
        let _m = PgMembershipRepository::new((*state.db_pool).clone())
            .create(Membership::new(user.id, org_id, role.id))
            .await?;
        let jti = format!("jti-{}", Uuid::now_v7());
        let now = Utc::now();
        let _s = PgSessionRepository::new((*state.db_pool).clone())
            .create(Session {
                id: Uuid::now_v7(),
                user_id: user.id,
                organization_id: org_id,
                jti: jti.clone(),
                refresh_token_id: None,
                id_token_hint: None,
                client_ip: None,
                user_agent: None,
                expires_at: now + Duration::seconds(3600),
                last_activity_at: now,
                is_active: true,
                created_at: now,
                updated_at: now,
            })
            .await?;
        let user_id = user.id;
        Ok((
            user_id,
            encode_token(
                &FloraClaims::new(
                    user_id,
                    jti,
                    org_id,
                    &user.email,
                    config.app.session_ttl_secs,
                ),
                &config.app.jwt_secret,
            ),
        ))
    }

    fn app(state: AppState) -> axum::Router {
        create_tasks_router().with_state(state)
    }

    async fn call(
        state: AppState,
        method: &str,
        uri: &str,
        token: &str,
        body: Option<Value>,
    ) -> anyhow::Result<(StatusCode, Value)> {
        let mut b = Request::builder()
            .method(method)
            .uri(uri)
            .header("Authorization", format!("Bearer {token}"));
        if body.is_some() {
            b = b.header("Content-Type", "application/json");
        }
        let payload = body.map_or_else(Body::empty, |v| Body::from(v.to_string()));
        let resp = app(state).oneshot(b.body(payload)?).await?;
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap_or_default();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Ok((status, json))
    }

    /// IDs of tasks in a workspace without any tenant filter (ground truth for the fixture).
    async fn unscoped_task_ids(pool: &PgPool, workspace_id: Uuid) -> anyhow::Result<Vec<Uuid>> {
        let ids = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM tasks
             WHERE workspace_id = $1 AND is_deleted = false
             ORDER BY id",
        )
        .bind(workspace_id)
        .fetch_all(pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(ids)
    }

    /// Workspace listing under the transaction-local `app.current_organization_id` GUC.
    async fn tenant_task_ids(
        executor: &mut PgConnection,
        workspace_id: Uuid,
    ) -> anyhow::Result<Vec<Uuid>> {
        let ids = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM tasks
             WHERE workspace_id = $1
               AND is_deleted = false
               AND organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid
             ORDER BY id",
        )
        .bind(workspace_id)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(ids)
    }

    /// Point lookup by task ID under the transaction-local tenant GUC.
    async fn tenant_task_visible(
        executor: &mut PgConnection,
        task_id: Uuid,
    ) -> anyhow::Result<bool> {
        let visible = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (
                 SELECT 1 FROM tasks
                 WHERE id = $1
                   AND is_deleted = false
                   AND organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid
             )",
        )
        .bind(task_id)
        .fetch_one(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(visible)
    }

    /// Creates a task through the router and returns its concrete ID.
    async fn create_task(state: &AppState, seed: &Seed, title: &str) -> anyhow::Result<Uuid> {
        let (status, body) = call(
            state.clone(),
            "POST",
            "/",
            &seed.token,
            Some(json!({
                "title": title,
                "workspace_id": seed.workspace_id,
                "assignee_id": seed.user_id
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "create {title}: {status} {body}"
        );
        let id = body["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("no id for {title}: {body}"))?;
        Ok(Uuid::parse_str(id)?)
    }

    /// Removes only the workspaces seeded by the test, matching the unique-fixture pattern.
    async fn delete_tasks_in_workspaces(
        pool: &PgPool,
        workspace_ids: &[Uuid],
    ) -> anyhow::Result<()> {
        for workspace_id in workspace_ids {
            let _ = sqlx::query("DELETE FROM tasks WHERE workspace_id = $1")
                .bind(*workspace_id)
                .execute(pool)
                .await
                .map_err(Error::from_sqlx)?;
        }
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 044)"]
    async fn db_task_create_and_get_roundtrip() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let (status, created) = call(state.clone(), "POST", "/", &seed.token,
            Some(json!({"title": "Contract task", "workspace_id": seed.workspace_id, "assignee_id": seed.user_id}))).await?;
        anyhow::ensure!(status == StatusCode::CREATED, "create {status}: {created}");
        let id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("no id: {created}"))?;
        let (status, got) = call(state, "GET", &format!("/{id}"), &seed.token, None).await?;
        anyhow::ensure!(status == StatusCode::OK, "get {status}: {got}");
        anyhow::ensure!(got["title"] == "Contract task", "title mismatch: {got}");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 044)"]
    async fn db_task_patch_status_and_assignee_tristate() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let (_, created) = call(state.clone(), "POST", "/", &seed.token,
            Some(json!({"title": "Patch task", "workspace_id": seed.workspace_id, "assignee_id": seed.user_id}))).await?;
        let id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("no id"))?;
        let (status, patched) = call(
            state.clone(),
            "PATCH",
            &format!("/{id}"),
            &seed.token,
            Some(json!({"status": "InProgress"})),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "patch {status}: {patched}");
        anyhow::ensure!(
            patched["status"] == "InProgress",
            "status not applied: {patched}"
        );
        // tri-state: null unassigns
        let (status, unassigned) = call(
            state.clone(),
            "PATCH",
            &format!("/{id}"),
            &seed.token,
            Some(json!({"assignee_id": null})),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "unassign {status}: {unassigned}");
        anyhow::ensure!(
            unassigned["assignee_id"].is_null(),
            "tri-state null did not clear assignee: {unassigned}"
        );
        // Fase 0b: the assignee guard must reject a user from another org even
        // when it runs on the tenant transaction's own executor (GUC = seed org).
        let seed_b = seed_member(&state, &config).await?;
        let user_a = Uuid::parse_str(&seed.user_id)?;
        let user_b = Uuid::parse_str(&seed_b.user_id)?;
        let pool: &PgPool = &state.db_pool;
        let mut tenant = begin_tenant(pool, seed.org_id).await?;

        let own_assignee =
            ensure_user_in_org_in_tx(&state, tenant.executor(), seed.org_id, user_a).await;
        anyhow::ensure!(
            own_assignee.is_ok(),
            "own assignee rejected by tenant guard: {own_assignee:?}"
        );
        let cross_assignee =
            ensure_user_in_org_in_tx(&state, tenant.executor(), seed.org_id, user_b).await;
        match cross_assignee {
            Err(Error::Validation { field, .. }) => anyhow::ensure!(
                field == "assignee_id",
                "cross-org assignee guard field mismatch: {field}"
            ),
            other => anyhow::bail!("cross-org assignee must fail validation: {other:?}"),
        }
        tenant.rollback().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 044)"]
    async fn db_task_soft_delete_hides_from_get() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let (_, created) = call(state.clone(), "POST", "/", &seed.token,
            Some(json!({"title": "Delete task", "workspace_id": seed.workspace_id, "assignee_id": seed.user_id}))).await?;
        let id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("no id"))?;
        let (status, _) = call(
            state.clone(),
            "DELETE",
            &format!("/{id}"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::NO_CONTENT, "delete {status}");
        let (status, _) = call(state, "GET", &format!("/{id}"), &seed.token, None).await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "deleted task still visible: {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 045)"]
    async fn db_task_cross_org_workspace_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;

        // Own workspace -> 201 (control).
        let (status, created) = call(
            state.clone(),
            "POST",
            "/",
            &seed_a.token,
            Some(json!({
                "title": "Own org task",
                "workspace_id": seed_a.workspace_id,
                "assignee_id": seed_a.user_id
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "own workspace should be accepted: {status} {created}"
        );

        // Workspace from another org -> 4xx, never 201 (OWASP A01/CWE-639).
        let (status, rejected) = call(
            state.clone(),
            "POST",
            "/",
            &seed_a.token,
            Some(json!({
                "title": "Cross-org task",
                "workspace_id": seed_b.workspace_id,
                "assignee_id": seed_a.user_id
            })),
        )
        .await?;
        anyhow::ensure!(
            status.is_client_error(),
            "cross-org workspace must be rejected, got {status}: {rejected}"
        );

        // Assignee from another org must also be rejected (BOLA via body field).
        let (status, rejected) = call(
            state.clone(),
            "POST",
            "/",
            &seed_a.token,
            Some(json!({
                "title": "Cross-org assignee task",
                "workspace_id": seed_a.workspace_id,
                "assignee_id": seed_b.user_id
            })),
        )
        .await?;
        anyhow::ensure!(
            status.is_client_error(),
            "cross-org assignee must be rejected, got {status}: {rejected}"
        );
        // Fase 0b: the same BOLA decisions must hold inside the tenant
        // transaction: both guards share the executor whose GUC is org A.
        let ws_a = Uuid::parse_str(&seed_a.workspace_id)?;
        let ws_b = Uuid::parse_str(&seed_b.workspace_id)?;
        let user_a = Uuid::parse_str(&seed_a.user_id)?;
        let user_b = Uuid::parse_str(&seed_b.user_id)?;
        let pool: &PgPool = &state.db_pool;
        let mut tenant = begin_tenant(pool, seed_a.org_id).await?;

        let own_workspace =
            ensure_workspace_in_org_in_tx(&state, tenant.executor(), seed_a.org_id, ws_a).await;
        anyhow::ensure!(
            own_workspace.is_ok(),
            "own workspace rejected by tenant guard: {own_workspace:?}"
        );
        let cross_workspace =
            ensure_workspace_in_org_in_tx(&state, tenant.executor(), seed_a.org_id, ws_b).await;
        match cross_workspace {
            Err(Error::Validation { field, .. }) => anyhow::ensure!(
                field == "workspace_id",
                "cross-org workspace guard field mismatch: {field}"
            ),
            other => anyhow::bail!("cross-org workspace must fail validation: {other:?}"),
        }

        let own_assignee =
            ensure_user_in_org_in_tx(&state, tenant.executor(), seed_a.org_id, user_a).await;
        anyhow::ensure!(
            own_assignee.is_ok(),
            "own assignee rejected by tenant guard: {own_assignee:?}"
        );
        let cross_assignee =
            ensure_user_in_org_in_tx(&state, tenant.executor(), seed_a.org_id, user_b).await;
        match cross_assignee {
            Err(Error::Validation { field, .. }) => anyhow::ensure!(
                field == "assignee_id",
                "cross-org assignee guard field mismatch: {field}"
            ),
            other => anyhow::bail!("cross-org assignee must fail validation: {other:?}"),
        }
        tenant.rollback().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (RLS fase 0)"]
    async fn db_task_tenant_guc_scoped_list_returns_own_org_ids() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let ws_a = Uuid::parse_str(&seed_a.workspace_id)?;
        let ws_b = Uuid::parse_str(&seed_b.workspace_id)?;

        let mut expected_a = vec![
            create_task(&state, &seed_a, "RLS task A1").await?,
            create_task(&state, &seed_a, "RLS task A2").await?,
        ];
        let expected_b = vec![create_task(&state, &seed_b, "RLS task B1").await?];
        expected_a.sort_unstable();

        let pool: &PgPool = &state.db_pool;
        let unscoped_a = unscoped_task_ids(pool, ws_a).await?;
        anyhow::ensure!(
            unscoped_a == expected_a,
            "org A fixture rows missing: {unscoped_a:?} != {expected_a:?}"
        );
        let unscoped_b = unscoped_task_ids(pool, ws_b).await?;
        anyhow::ensure!(
            unscoped_b == expected_b,
            "org B fixture rows missing: {unscoped_b:?} != {expected_b:?}"
        );

        let mut tx = begin_tenant(pool, seed_a.org_id).await?;
        let scoped_a = tenant_task_ids(tx.executor(), ws_a).await?;
        anyhow::ensure!(
            scoped_a == expected_a,
            "valid tenant GUC must return exactly org A rows: {scoped_a:?} != {expected_a:?}"
        );
        tx.rollback().await?;

        delete_tasks_in_workspaces(pool, &[ws_a, ws_b]).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (RLS fase 0)"]
    async fn db_task_tenant_guc_wrong_org_hides_cross_org_ids() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let ws_a = Uuid::parse_str(&seed_a.workspace_id)?;
        let ws_b = Uuid::parse_str(&seed_b.workspace_id)?;

        let id_a1 = create_task(&state, &seed_a, "RLS cross-org A1").await?;
        let id_a2 = create_task(&state, &seed_a, "RLS cross-org A2").await?;
        let id_b = create_task(&state, &seed_b, "RLS cross-org B1").await?;

        let pool: &PgPool = &state.db_pool;
        let unscoped_a = unscoped_task_ids(pool, ws_a).await?;
        anyhow::ensure!(
            unscoped_a.len() == 2 && unscoped_a.contains(&id_a1) && unscoped_a.contains(&id_a2),
            "cross-org fixture must really exist: {unscoped_a:?}"
        );

        // Org B's GUC must hide org A's IDs even though the rows are present.
        let mut tx = begin_tenant(pool, seed_b.org_id).await?;
        anyhow::ensure!(
            !tenant_task_visible(tx.executor(), id_a1).await?,
            "org A task {id_a1} leaked under org B tenant GUC"
        );
        anyhow::ensure!(
            !tenant_task_visible(tx.executor(), id_a2).await?,
            "org A task {id_a2} leaked under org B tenant GUC"
        );
        anyhow::ensure!(
            tenant_task_visible(tx.executor(), id_b).await?,
            "org B task {id_b} invisible under its own tenant GUC"
        );
        let cross_list = tenant_task_ids(tx.executor(), ws_a).await?;
        anyhow::ensure!(
            cross_list.is_empty(),
            "cross-org workspace listing leaked rows: {cross_list:?}"
        );
        let own_list = tenant_task_ids(tx.executor(), ws_b).await?;
        anyhow::ensure!(
            own_list == vec![id_b],
            "own workspace listing under org B GUC: {own_list:?}"
        );
        tx.rollback().await?;

        delete_tasks_in_workspaces(pool, &[ws_a, ws_b]).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (RLS fase 0)"]
    async fn db_task_missing_tenant_guc_hides_existing_ids() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let ws = Uuid::parse_str(&seed.workspace_id)?;
        let id = create_task(&state, &seed, "RLS no-GUC task").await?;

        let pool: &PgPool = &state.db_pool;
        let unscoped = unscoped_task_ids(pool, ws).await?;
        anyhow::ensure!(
            unscoped == vec![id],
            "no-GUC fixture row must exist: {unscoped:?}"
        );

        let mut tx = pool.begin().await.map_err(Error::from_sqlx)?;
        let guc: Option<String> =
            sqlx::query_scalar("SELECT current_setting('app.current_organization_id', true)")
                .fetch_one(&mut *tx)
                .await
                .map_err(Error::from_sqlx)?;
        anyhow::ensure!(
            guc.as_deref().unwrap_or_default().is_empty(),
            "fresh session GUC must be unset or empty: {guc:?}"
        );
        anyhow::ensure!(
            !tenant_task_visible(&mut tx, id).await?,
            "task {id} visible without a tenant GUC"
        );
        let list = tenant_task_ids(&mut tx, ws).await?;
        anyhow::ensure!(
            list.is_empty(),
            "workspace listing leaked rows without a tenant GUC: {list:?}"
        );
        tx.rollback().await.map_err(Error::from_sqlx)?;

        delete_tasks_in_workspaces(pool, &[ws]).await?;
        Ok(())
    }

    async fn seed_teammate(
        state: &AppState,
        org_id: Uuid,
        display_name: &str,
    ) -> anyhow::Result<Uuid> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user = PgUserRepository::new((*state.db_pool).clone())
            .create(User::new(
                &format!("teammate-{uniq}@example.test"),
                display_name,
            ))
            .await?;
        let role = PgRoleRepository::new((*state.db_pool).clone())
            .create(Role::new(org_id, &format!("Member-{uniq}")))
            .await?;
        let _m = PgMembershipRepository::new((*state.db_pool).clone())
            .create(Membership::new(user.id, org_id, role.id))
            .await?;
        Ok(user.id)
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 139)"]
    async fn db_task_workspace_list_includes_unassigned_and_teammate_tasks() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let bob_id = seed_teammate(&state, seed_a.org_id, "Bob Teammate").await?;

        let (st_unassigned, _) = call(
            state.clone(),
            "POST",
            "/",
            &seed_a.token,
            Some(json!({
                "title": "Unassigned task", "workspace_id": seed_a.workspace_id
            })),
        )
        .await?;
        anyhow::ensure!(st_unassigned == StatusCode::CREATED);
        let (st_own, _) = call(state.clone(), "POST", "/", &seed_a.token, Some(json!({
            "title": "Own task", "workspace_id": seed_a.workspace_id, "assignee_id": seed_a.user_id
        }))).await?;
        anyhow::ensure!(st_own == StatusCode::CREATED);
        let (st_bob, _) = call(state.clone(), "POST", "/", &seed_a.token, Some(json!({
            "title": "Bob task", "workspace_id": seed_a.workspace_id, "assignee_id": bob_id.to_string()
        }))).await?;
        anyhow::ensure!(st_bob == StatusCode::CREATED);
        let _ = create_task(&state, &seed_b, "Org B task").await?;

        let (status, list) = call(
            state.clone(),
            "GET",
            &format!("/?workspace_id={}", seed_a.workspace_id),
            &seed_a.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list {status}: {list}");
        let items = list
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {list}"))?;
        anyhow::ensure!(
            items.len() == 3,
            "expected 3 workspace tasks, got {}: {list}",
            items.len()
        );
        let unassigned = items
            .iter()
            .find(|t| t["title"] == "Unassigned task")
            .ok_or_else(|| anyhow::anyhow!("missing unassigned"))?;
        anyhow::ensure!(
            unassigned["assignee_name"].is_null(),
            "expected null assignee_name: {unassigned}"
        );
        let bob_item = items
            .iter()
            .find(|t| t["title"] == "Bob task")
            .ok_or_else(|| anyhow::anyhow!("missing bob task"))?;
        anyhow::ensure!(
            bob_item["assignee_name"] == "Bob Teammate",
            "expected Bob Teammate: {bob_item}"
        );

        let (f_status, f_list) = call(
            state.clone(),
            "GET",
            &format!(
                "/?workspace_id={}&assignee_id={bob_id}",
                seed_a.workspace_id
            ),
            &seed_a.token,
            None,
        )
        .await?;
        anyhow::ensure!(f_status == StatusCode::OK, "filtered {f_status}: {f_list}");
        let f_items = f_list
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {f_list}"))?;
        anyhow::ensure!(
            f_items.len() == 1 && f_items[0]["title"] == "Bob task",
            "filter mismatch: {f_list}"
        );

        let (x_status, x_body) = call(
            state,
            "GET",
            &format!(
                "/?workspace_id={}&assignee_id={}",
                seed_a.workspace_id, seed_b.user_id
            ),
            &seed_a.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            x_status == StatusCode::UNPROCESSABLE_ENTITY && x_body["field"] == "assignee_id",
            "cross-org assignee filter must fail 422: {x_status} {x_body}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 140)"]
    async fn db_task_list_hides_cross_org_assignee_name() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let teammate_id = seed_teammate(&state, seed_a.org_id, "Bob Teammate").await?;

        let (st_teammate, teammate_body) = call(
            state.clone(),
            "POST",
            "/",
            &seed_a.token,
            Some(json!({
                "title": "Teammate task",
                "workspace_id": seed_a.workspace_id,
                "assignee_id": teammate_id.to_string()
            })),
        )
        .await?;
        anyhow::ensure!(
            st_teammate == StatusCode::CREATED,
            "create teammate task: {st_teammate} {teammate_body}"
        );

        // Legacy cross-org assignment written below the API, bypassing the guard.
        let ws_a = Uuid::parse_str(&seed_a.workspace_id)?;
        let creator_a = Uuid::parse_str(&seed_a.user_id)?;
        let assignee_b = Uuid::parse_str(&seed_b.user_id)?;
        let mut legacy = Task::new(ws_a, seed_a.org_id, creator_a, "Legacy cross-org task");
        legacy.assignee_id = Some(assignee_b);

        let pool: &PgPool = &state.db_pool;
        let mut tx = pool.begin().await.map_err(Error::from_sqlx)?;
        let _created = PgTaskRepository::create_in_tx(&mut tx, &legacy).await?;
        tx.commit().await.map_err(Error::from_sqlx)?;

        let (status, list) = call(
            state.clone(),
            "GET",
            &format!("/?workspace_id={}", seed_a.workspace_id),
            &seed_a.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list {status}: {list}");
        let items = list
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {list}"))?;

        let legacy_item = items
            .iter()
            .find(|t| t["title"] == "Legacy cross-org task")
            .ok_or_else(|| anyhow::anyhow!("missing legacy task: {list}"))?;
        anyhow::ensure!(
            legacy_item["assignee_id"] == seed_b.user_id,
            "legacy assignee_id must stay stored: {legacy_item}"
        );
        anyhow::ensure!(
            legacy_item["assignee_name"].is_null(),
            "cross-org assignee name leaked: {legacy_item}"
        );

        let teammate_item = items
            .iter()
            .find(|t| t["title"] == "Teammate task")
            .ok_or_else(|| anyhow::anyhow!("missing teammate task: {list}"))?;
        anyhow::ensure!(
            teammate_item["assignee_name"] == "Bob Teammate",
            "in-org assignee name must resolve: {teammate_item}"
        );

        delete_tasks_in_workspaces(pool, &[ws_a]).await?;
        Ok(())
    }
    fn multipart_csv(
        workspace_id: &str,
        csv: &str,
        assignee_id: Option<&str>,
    ) -> (String, Vec<u8>) {
        let boundary = format!("----flora{}", Uuid::now_v7());
        let mut body = Vec::new();
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"workspace_id\"\r\n\r\n{workspace_id}\r\n"
            )
            .as_bytes(),
        );
        if let Some(assignee_id) = assignee_id {
            body.extend_from_slice(
                format!(
                    "--{boundary}\r\nContent-Disposition: form-data; name=\"assignee_id\"\r\n\r\n{assignee_id}\r\n"
                )
                .as_bytes(),
            );
        }
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"tasks.csv\"\r\nContent-Type: text/csv\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(csv.as_bytes());
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        (boundary, body)
    }

    async fn raw_request(
        state: AppState,
        request: Request<Body>,
    ) -> anyhow::Result<(StatusCode, HeaderMap, Vec<u8>)> {
        let resp = app(state).oneshot(request).await?;
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await?
            .to_vec();
        Ok((status, headers, bytes))
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 171)"]
    async fn db_task_export_csv_scoped_to_workspace_and_org() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let alice = seed_member(&state, &config).await?;
        let bob = seed_member(&state, &config).await?;
        let _ = create_task(&state, &alice, "primeira").await?;
        let _ = create_task(&state, &alice, "segunda, com vírgula").await?;
        let _ = create_task(&state, &alice, "=SUM(A1)").await?;
        let _ = create_task(&state, &bob, "de bob").await?;

        let request = Request::builder()
            .method("GET")
            .uri(format!("/export?workspace_id={}", alice.workspace_id))
            .header("Authorization", format!("Bearer {}", alice.token))
            .body(Body::empty())?;
        let (status, headers, bytes) = raw_request(state.clone(), request).await?;
        anyhow::ensure!(status == StatusCode::OK, "export: {status}");
        anyhow::ensure!(
            headers
                .get("content-type")
                .and_then(|value| value.to_str().ok())
                == Some("text/csv; charset=utf-8"),
            "content-type must be CSV"
        );
        anyhow::ensure!(
            headers
                .get("content-disposition")
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value.contains("flora-tasks.csv")),
            "content-disposition must name the file"
        );
        let body = String::from_utf8(bytes)?;
        let body = body.strip_prefix('\u{feff}').unwrap_or(&body);
        anyhow::ensure!(
            body.starts_with("id,title,description,status,assignee_id,created_at,updated_at\n"),
            "unexpected header: {body}"
        );
        anyhow::ensure!(body.contains("primeira"), "first task missing: {body}");
        anyhow::ensure!(
            body.contains("\"segunda, com vírgula\""),
            "comma field must be quoted: {body}"
        );
        anyhow::ensure!(!body.contains("de bob"), "cross-workspace leak: {body}");
        anyhow::ensure!(
            body.contains("'=SUM(A1)"),
            "formula prefix must be neutralized: {body}"
        );

        // Workspace from another org is rejected by the tenant guard (422).
        let request = Request::builder()
            .method("GET")
            .uri(format!("/export?workspace_id={}", bob.workspace_id))
            .header("Authorization", format!("Bearer {}", alice.token))
            .body(Body::empty())?;
        let (status, _, _) = raw_request(state, request).await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "cross-org workspace must be rejected: {status}"
        );
        Ok(())
    }

    async fn assert_cross_org_assignee_aborts_import(
        state: &AppState,
        alice: &Seed,
        bob: &Seed,
    ) -> anyhow::Result<()> {
        // Assignee from another org aborts the import via the tenant guard (spec 204).
        let payload = json!({
            "workspace_id": alice.workspace_id,
            "tasks": [{ "title": "intrusa assignee", "assignee_id": bob.user_id }]
        });
        let request = Request::builder()
            .method("POST")
            .uri("/import/json")
            .header("Authorization", format!("Bearer {}", alice.token))
            .header("Content-Type", "application/json")
            .body(Body::from(payload.to_string()))?;
        let (status, _, _) = raw_request(state.clone(), request).await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "cross-org assignee must be rejected: {status}"
        );
        let intruder_tasks: Vec<(String,)> =
            sqlx::query_as("SELECT title FROM tasks WHERE title = 'intrusa assignee'")
                .fetch_all(&*state.db_pool)
                .await?;
        anyhow::ensure!(
            intruder_tasks.is_empty(),
            "cross-org assignee must create nothing: {intruder_tasks:?}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 171)"]
    async fn db_task_import_json_creates_valid_items_and_reports_invalid() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let alice = seed_member(&state, &config).await?;
        let payload = json!({
            "workspace_id": alice.workspace_id,
            "tasks": [
                { "title": "importada json um", "description": "desc", "status": "InProgress" },
                { "title": "  " },
                { "title": "importada json dois", "status": "Done" },
                { "title": "importada json três", "status": "Weird" },
                { "title": "importada json quatro", "assignee_id": alice.user_id }
            ]
        });
        let request = Request::builder()
            .method("POST")
            .uri("/import/json")
            .header("Authorization", format!("Bearer {}", alice.token))
            .header("Content-Type", "application/json")
            .body(Body::from(payload.to_string()))?;
        let (status, _, bytes) = raw_request(state.clone(), request).await?;
        anyhow::ensure!(status == StatusCode::OK, "json import: {status}");
        let summary: Value = serde_json::from_slice(&bytes)?;
        anyhow::ensure!(summary["imported"] == 3, "imported: {summary}");
        anyhow::ensure!(summary["skipped"] == 2, "skipped: {summary}");
        let errors = summary["errors"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("missing errors: {summary}"))?;
        anyhow::ensure!(errors.len() == 2, "errors: {summary}");
        anyhow::ensure!(
            errors[0]["line"] == 2,
            "first error must point at item 2: {summary}"
        );
        anyhow::ensure!(
            errors[1]["line"] == 4,
            "second error must point at item 4: {summary}"
        );

        let workspace_id = Uuid::parse_str(&alice.workspace_id)?;
        let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(
            "SELECT title, status::text, assignee_id::text FROM tasks WHERE workspace_id = $1 ORDER BY id",
        )
        .bind(workspace_id)
        .fetch_all(&*state.db_pool)
        .await?;
        anyhow::ensure!(rows.len() == 3, "three tasks must be created: {rows:?}");
        let by_title = |wanted: &str| rows.iter().find(|(title, _, _)| title == wanted);
        anyhow::ensure!(
            by_title("importada json um").is_some_and(|(_, status, _)| status == "InProgress"),
            "status must be imported: {rows:?}"
        );
        anyhow::ensure!(
            by_title("importada json dois").is_some_and(|(_, status, _)| status == "Done"),
            "status must be imported: {rows:?}"
        );
        anyhow::ensure!(
            by_title("importada json quatro")
                .is_some_and(|(_, _, assignee)| assignee.as_deref() == Some(alice.user_id.as_str())),
            "assignee must be persisted: {rows:?}"
        );

        // Import into a workspace from another org is rejected by the tenant guard.
        let bob = seed_member(&state, &config).await?;
        let payload = json!({
            "workspace_id": bob.workspace_id,
            "tasks": [{ "title": "intrusa json" }]
        });
        let request = Request::builder()
            .method("POST")
            .uri("/import/json")
            .header("Authorization", format!("Bearer {}", alice.token))
            .header("Content-Type", "application/json")
            .body(Body::from(payload.to_string()))?;
        let (status, _, _) = raw_request(state.clone(), request).await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "cross-org json import must be rejected: {status}"
        );
        let bob_workspace = Uuid::parse_str(&bob.workspace_id)?;
        let intruders: Vec<(String,)> =
            sqlx::query_as("SELECT title FROM tasks WHERE workspace_id = $1")
                .bind(bob_workspace)
                .fetch_all(&*state.db_pool)
                .await?;
        anyhow::ensure!(
            intruders.is_empty(),
            "nothing may be created cross-org: {intruders:?}"
        );

        assert_cross_org_assignee_aborts_import(&state, &alice, &bob).await?;
        Ok(())
    }

    async fn assert_csv_form_assignee_defaults_and_rejects_invalid(
        state: &AppState,
        alice: &Seed,
    ) -> anyhow::Result<()> {
        // Form assignee defaults rows without a column assignee (spec 206).
        let (boundary, body) = multipart_csv(
            &alice.workspace_id,
            "title,description\nimportada formfield,via campo\n",
            Some(alice.user_id.as_str()),
        );
        let request = Request::builder()
            .method("POST")
            .uri("/import")
            .header("Authorization", format!("Bearer {}", alice.token))
            .header(
                "Content-Type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))?;
        let (status, _, bytes) = raw_request(state.clone(), request).await?;
        anyhow::ensure!(status == StatusCode::OK, "csv form import: {status}");
        let summary: Value = serde_json::from_slice(&bytes)?;
        anyhow::ensure!(summary["imported"] == 1, "imported: {summary}");
        let workspace_id = Uuid::parse_str(&alice.workspace_id)?;
        let assignee: Option<String> = sqlx::query_scalar(
            "SELECT assignee_id::text FROM tasks WHERE workspace_id = $1 AND title = 'importada formfield'",
        )
        .bind(workspace_id)
        .fetch_one(&*state.db_pool)
        .await?;
        anyhow::ensure!(
            assignee.as_deref() == Some(alice.user_id.as_str()),
            "form assignee must be persisted: {assignee:?}"
        );

        // Invalid form assignee is rejected before anything is created.
        let (boundary, body) = multipart_csv(
            &alice.workspace_id,
            "title\nnao deve existir206\n",
            Some("not-a-uuid"),
        );
        let request = Request::builder()
            .method("POST")
            .uri("/import")
            .header("Authorization", format!("Bearer {}", alice.token))
            .header(
                "Content-Type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))?;
        let (status, _, _) = raw_request(state.clone(), request).await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "invalid form assignee must be 422: {status}"
        );
        let created: Vec<(String,)> = sqlx::query_as(
            "SELECT title FROM tasks WHERE workspace_id = $1 AND title = 'nao deve existir206'",
        )
        .bind(workspace_id)
        .fetch_all(&*state.db_pool)
        .await?;
        anyhow::ensure!(
            created.is_empty(),
            "invalid form assignee creates nothing: {created:?}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 171)"]
    async fn db_task_import_csv_creates_valid_rows_and_reports_invalid() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let alice = seed_member(&state, &config).await?;
        let csv = format!(
            "title,description,status,assignee_id\n\
             importada um,desc,InProgress,{}\n\
             ,sem título,Todo,\n\
             importada dois,,Done,\n\
             importada três,,Weird,\n\
             '=SUM(A1),,Todo,not-a-uuid\n\
             '=SUM(A1),,Todo,\n",
            alice.user_id
        );
        let (boundary, body) = multipart_csv(&alice.workspace_id, &csv, None);
        let request = Request::builder()
            .method("POST")
            .uri("/import")
            .header("Authorization", format!("Bearer {}", alice.token))
            .header(
                "Content-Type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))?;
        let (status, _, bytes) = raw_request(state.clone(), request).await?;
        anyhow::ensure!(status == StatusCode::OK, "import: {status}");
        let summary: Value = serde_json::from_slice(&bytes)?;
        anyhow::ensure!(summary["imported"] == 3, "imported: {summary}");
        anyhow::ensure!(summary["skipped"] == 3, "skipped: {summary}");
        let errors = summary["errors"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("missing errors: {summary}"))?;
        anyhow::ensure!(errors.len() == 3, "errors: {summary}");

        let workspace_id = Uuid::parse_str(&alice.workspace_id)?;
        let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(
            "SELECT title, status::text, assignee_id::text FROM tasks WHERE workspace_id = $1 ORDER BY id",
        )
        .bind(workspace_id)
        .fetch_all(&*state.db_pool)
        .await?;
        anyhow::ensure!(rows.len() == 3, "three tasks must be created: {rows:?}");
        // Match by title: ORDER BY title would depend on the database collation.
        let by_title = |wanted: &str| rows.iter().find(|(title, _, _)| title == wanted);
        anyhow::ensure!(
            by_title("=SUM(A1)").is_some_and(|(_, status, _)| status == "Todo"),
            "the exported formula guard must be restored: {rows:?}"
        );
        anyhow::ensure!(
            by_title("importada um")
                .is_some_and(|(_, _, assignee)| assignee.as_deref() == Some(alice.user_id.as_str())),
            "assignee must be persisted: {rows:?}"
        );
        anyhow::ensure!(
            by_title("importada dois").is_some_and(|(_, status, _)| status == "Done"),
            "status must be imported: {rows:?}"
        );
        anyhow::ensure!(by_title("importada um").is_some(), "titles: {rows:?}");

        assert_csv_form_assignee_defaults_and_rejects_invalid(&state, &alice).await?;

        // Import into a workspace from another org is rejected by the tenant guard.
        let bob = seed_member(&state, &config).await?;
        let (boundary, body) = multipart_csv(&bob.workspace_id, "title\nintrusa\n", None);
        let request = Request::builder()
            .method("POST")
            .uri("/import")
            .header("Authorization", format!("Bearer {}", alice.token))
            .header(
                "Content-Type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))?;
        let (status, _, _) = raw_request(state, request).await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "cross-org import must be rejected: {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 177)"]
    #[expect(
        clippy::too_many_lines,
        reason = "one scenario covers Viewer denial, reads, import and the Member matrix"
    )]
    async fn db_viewer_cannot_write_or_delete_tasks() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let alice = seed_member(&state, &config).await?;
        let viewer_token = seed_viewer(&state, &config, alice.org_id).await?;

        let (status, created) = call(
            state.clone(),
            "POST",
            "/",
            &alice.token,
            Some(json!({
                "title": "Tarefa comprometida",
                "workspace_id": alice.workspace_id
            })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "create: {status} {created}");
        let task_id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing task id: {created}"))?
            .to_string();

        // Viewer can read (membership) but cannot write/delete/import (177).
        let (status, listed) = call(
            state.clone(),
            "GET",
            &format!("/?workspace_id={}", alice.workspace_id),
            &viewer_token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "viewer list: {status} {listed}");

        let (status, body) = call(
            state.clone(),
            "POST",
            "/",
            &viewer_token,
            Some(json!({
                "title": "intrusa",
                "workspace_id": alice.workspace_id
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer create must be 403: {status} {body}"
        );

        let (status, body) = call(
            state.clone(),
            "PATCH",
            &format!("/{task_id}"),
            &viewer_token,
            Some(json!({ "title": "hackeada" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer patch must be 403: {status} {body}"
        );

        let (status, body) = call(
            state.clone(),
            "DELETE",
            &format!("/{task_id}"),
            &viewer_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer delete must be 403: {status} {body}"
        );

        let (boundary, body) = multipart_csv(&alice.workspace_id, "title\nintrusa\n", None);
        let request = Request::builder()
            .method("POST")
            .uri("/import")
            .header("Authorization", format!("Bearer {viewer_token}"))
            .header(
                "Content-Type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))?;
        let (status, _, _) = raw_request(state.clone(), request).await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer import must be 403: {status}"
        );

        let (status, kept) = call(
            state.clone(),
            "GET",
            &format!("/{task_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK && kept["title"] == "Tarefa comprometida",
            "task must survive viewer attempts: {status} {kept}"
        );

        // L1: the forbidden import must not have created the intrusa task.
        let (status, listed) = call(
            state.clone(),
            "GET",
            &format!("/?workspace_id={}", alice.workspace_id),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "owner list: {status} {listed}");
        anyhow::ensure!(
            !listed
                .as_array()
                .is_some_and(|items| items.iter().any(|t| t["title"] == "intrusa")),
            "viewer import must not create tasks: {listed}"
        );

        // Member matrix (177): writer creates but cannot delete.
        let (_member_id, member_token) =
            seed_actor_with_permissions(&state, &config, alice.org_id, json!(["task:write"]))
                .await?;
        let (status, created) = call(
            state.clone(),
            "POST",
            "/",
            &member_token,
            Some(json!({
                "title": "Tarefa do membro",
                "workspace_id": alice.workspace_id
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "member create must succeed: {status} {created}"
        );
        let member_task_id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing member task id: {created}"))?
            .to_string();
        let (status, body) = call(
            state.clone(),
            "DELETE",
            &format!("/{member_task_id}"),
            &member_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "member delete must be 403: {status} {body}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 178)"]
    async fn db_task_assign_requires_permission() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let alice = seed_member(&state, &config).await?;
        let (writer_id, writer_token) =
            seed_actor_with_permissions(&state, &config, alice.org_id, json!(["task:write"]))
                .await?;
        let (_assigner_id, assigner_token) = seed_actor_with_permissions(
            &state,
            &config,
            alice.org_id,
            json!(["task:write", "task:assign"]),
        )
        .await?;

        // Writer without task:assign cannot create a task assigned to alice.
        let (status, body) = call(
            state.clone(),
            "POST",
            "/",
            &writer_token,
            Some(json!({
                "title": "atribuída sem permissão",
                "workspace_id": alice.workspace_id,
                "assignee_id": alice.user_id
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "writer assign-create must be 403: {status} {body}"
        );

        // Writer without task:assign still creates unassigned and self-assigned tasks.
        let (status, created) = call(
            state.clone(),
            "POST",
            "/",
            &writer_token,
            Some(json!({
                "title": "sem responsável",
                "workspace_id": alice.workspace_id
            })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "create: {status} {created}");
        let task_id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing task id: {created}"))?
            .to_string();

        let (status, body) = call(
            state.clone(),
            "POST",
            "/",
            &writer_token,
            Some(json!({
                "title": "para si",
                "workspace_id": alice.workspace_id,
                "assignee_id": writer_id.to_string()
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "writer self-assign must succeed: {status} {body}"
        );

        // Writer cannot reassign the unassigned task to alice, but can unassign.
        let (status, body) = call(
            state.clone(),
            "PATCH",
            &format!("/{task_id}"),
            &writer_token,
            Some(json!({ "assignee_id": alice.user_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "writer reassign must be 403: {status} {body}"
        );

        // Assigner (task:assign) assigns successfully.
        let (status, body) = call(
            state.clone(),
            "PATCH",
            &format!("/{task_id}"),
            &assigner_token,
            Some(json!({ "assignee_id": alice.user_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK && body["assignee_id"] == alice.user_id,
            "assigner reassign must succeed: {status} {body}"
        );

        // Writer can unassign (transition to null stays at write level).
        let (status, body) = call(
            state.clone(),
            "PATCH",
            &format!("/{task_id}"),
            &writer_token,
            Some(json!({ "assignee_id": Value::Null })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK && body["assignee_id"].is_null(),
            "writer unassign must succeed: {status} {body}"
        );
        Ok(())
    }
}
