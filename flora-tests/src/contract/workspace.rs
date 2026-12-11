//! DB-gated contract tests for workspace management endpoints (cycle 044).
//!
//! These replace the previous `Ok(())` stubs with real assertions on the
//! Axum router backed by a disposable PostgreSQL 18. They run only with
//! `FLORA_DATABASE__POSTGRES_URL` set and `#[ignore]` (the `db-tests` CI leg).

#[cfg(test)]
mod db {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use chrono::{Duration, Utc};
    use flora_api::routes::workspace::create_workspace_router;
    use flora_api::state::AppState;
    use flora_core::config::Config;
    use flora_core::migrations::run_migrations;
    use flora_core::models::{
        Channel, ChannelType, File, Membership, Message, Note, Organization, Role, Session, Task,
        User, Workspace,
    };
    use flora_core::repositories::{
        PgChannelRepository, PgFileRepository, PgMembershipRepository, PgMessageRepository,
        PgNoteRepository, PgOrganizationRepository, PgRoleRepository, PgSessionRepository,
        PgTaskRepository, PgUserRepository, PgWorkspaceRepository,
    };
    use flora_core::rls::begin_tenant;
    use flora_core::traits::{
        ChannelRepository, FileRepository, MembershipRepository, MessageRepository,
        OrganizationRepository, RoleRepository, SessionRepository, TaskRepository, UserRepository,
        WorkspaceRepository,
    };
    use flora_core::utils::jwt::{FloraClaims, encode_token};
    use serde_json::Value;
    use sqlx::PgPool;
    use tower::ServiceExt;

    use super::super::auth::make_test_state;

    struct Seed {
        org: Organization,
        user_id: uuid::Uuid,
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
        let uniq = uuid::Uuid::now_v7().simple().to_string();
        let user = PgUserRepository::new((*state.db_pool).clone())
            .create(User::new(
                &format!("ws-{uniq}@example.test"),
                "WS Test User",
            ))
            .await?;
        let org = PgOrganizationRepository::new((*state.db_pool).clone())
            .create(Organization::new(
                &format!("WsOrg {uniq}"),
                &format!("wsorg-{uniq}"),
            ))
            .await?;
        let role = PgRoleRepository::new((*state.db_pool).clone())
            .create(Role::new(org.id, "Owner"))
            .await?;
        let _membership = PgMembershipRepository::new((*state.db_pool).clone())
            .create(Membership::new(user.id, org.id, role.id))
            .await?;
        let jti = format!("jti-{}", uuid::Uuid::now_v7());
        let now = Utc::now();
        let _session = PgSessionRepository::new((*state.db_pool).clone())
            .create(Session {
                id: uuid::Uuid::now_v7(),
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
        Ok(Seed {
            org,
            user_id: user.id,
            token,
        })
    }

    fn ws_app(state: AppState) -> axum::Router {
        create_workspace_router().with_state(state)
    }

    async fn json_body(resp: axum::response::Response) -> Value {
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap_or_default();
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    }

    async fn authed_get(
        state: AppState,
        path: &str,
        token: &str,
    ) -> anyhow::Result<(StatusCode, Value)> {
        let resp = ws_app(state)
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(path)
                    .header("Authorization", format!("Bearer {token}"))
                    .body(Body::empty())?,
            )
            .await?;
        let status = resp.status();
        Ok((status, json_body(resp).await))
    }

    async fn assert_cross_org_workspace_mutations_forbidden(
        state: &AppState,
        token: &str,
        workspace_id: uuid::Uuid,
        owner_token: &str,
    ) -> anyhow::Result<()> {
        let auth_header = format!("Bearer {token}");
        let cross_get = ws_app(state.clone())
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(format!("/{workspace_id}"))
                    .header("Authorization", auth_header.as_str())
                    .body(Body::empty())?,
            )
            .await?;
        anyhow::ensure!(
            cross_get.status() == StatusCode::FORBIDDEN,
            "cross-org GET status {}",
            cross_get.status()
        );

        let cross_patch = ws_app(state.clone())
            .oneshot(
                Request::builder()
                    .method("PATCH")
                    .uri(format!("/{workspace_id}"))
                    .header("Authorization", auth_header.as_str())
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"name":"x"}"#))?,
            )
            .await?;
        anyhow::ensure!(
            cross_patch.status() == StatusCode::FORBIDDEN,
            "cross-org PATCH status {}",
            cross_patch.status()
        );

        let cross_delete = ws_app(state.clone())
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/{workspace_id}"))
                    .header("Authorization", auth_header.as_str())
                    .body(Body::empty())?,
            )
            .await?;
        anyhow::ensure!(
            cross_delete.status() == StatusCode::FORBIDDEN,
            "cross-org DELETE status {}",
            cross_delete.status()
        );

        // A cross-org attempt must not mutate the foreign workspace: the owner
        // still reads it with its original name after GET/PATCH/DELETE attempts.
        let (owner_status, owner_body) =
            authed_get(state.clone(), &format!("/{workspace_id}"), owner_token).await?;
        anyhow::ensure!(
            owner_status == StatusCode::OK,
            "owner GET after cross-org attempts status {owner_status}: {owner_body}"
        );
        anyhow::ensure!(
            owner_body["name"] == "WS-B",
            "cross-org mutation changed the workspace: {owner_body}"
        );

        Ok(())
    }

    async fn assert_tenant_guc_bound_and_not_leaked(
        state: &AppState,
        org_id: uuid::Uuid,
    ) -> anyhow::Result<()> {
        let org_a_text = org_id.to_string();
        let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
        let bound = sqlx::query_scalar::<_, String>(
            "SELECT current_setting('app.current_organization_id', true)",
        )
        .fetch_one(tenant.executor())
        .await?;
        anyhow::ensure!(
            bound == org_a_text,
            "tenant GUC must be bound to Org A {org_a_text}: {bound}"
        );

        tenant.reassert().await?;
        let reasserted = sqlx::query_scalar::<_, String>(
            "SELECT current_setting('app.current_organization_id', true)",
        )
        .fetch_one(tenant.executor())
        .await?;
        anyhow::ensure!(
            reasserted == org_a_text,
            "reasserted tenant GUC must stay on Org A {org_a_text}: {reasserted}"
        );

        tenant.commit().await?;

        for _ in 0..5 {
            tokio::task::yield_now().await;
        }
        let mut verified = 0_usize;
        let mut held = Vec::new();
        while let Some(mut conn) = state.db_pool.try_acquire() {
            let residual = sqlx::query_scalar::<_, Option<String>>(
                "SELECT current_setting('app.current_organization_id', true)",
            )
            .fetch_one(&mut *conn)
            .await?;
            let clean = residual.as_deref().unwrap_or_default().is_empty();
            anyhow::ensure!(clean, "tenant GUC leaked after commit: {residual:?}");
            held.push(conn);
            verified += 1;
        }
        anyhow::ensure!(
            verified > 0,
            "no pooled connection available for the post-commit GUC leak check"
        );
        drop(held);

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 044)"]
    async fn db_workspace_list_returns_seeded_workspace() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let repo = PgWorkspaceRepository::new((*state.db_pool).clone());
        let ws = repo
            .create(Workspace::new(seed.org.id, "Contract WS", None))
            .await?;

        let (status, body) = authed_get(state, "/", &seed.token).await?;
        anyhow::ensure!(status == StatusCode::OK, "list status {status}: {body}");
        let arr = body
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("not an array: {body}"))?;
        anyhow::ensure!(
            arr.iter().any(|w| w["id"] == ws.id.to_string()),
            "workspace missing: {body}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 064)"]
    async fn db_n3_cross_org_role_lookup_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let repo = PgRoleRepository::new((*state.db_pool).clone());
        let role_b = repo
            .find_by_organization_id(seed_b.org.id)
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("no role seeded for org B"))?;

        let cross = repo
            .find_by_id_and_organization(role_b.id, seed_a.org.id)
            .await?;
        anyhow::ensure!(cross.is_none(), "CROSS-ORG ROLE LEAK");

        let own = repo
            .find_by_id_and_organization(role_b.id, seed_b.org.id)
            .await?;
        anyhow::ensure!(own.is_some(), "own role must still resolve");

        let mut cross_tenant = begin_tenant(&state.db_pool, seed_a.org.id).await?;
        let cross_in_tx = repo
            .find_by_id_and_organization_in_tx(cross_tenant.executor(), role_b.id, seed_a.org.id)
            .await?;
        anyhow::ensure!(cross_in_tx.is_none(), "CROSS-ORG ROLE LEAK IN TENANT TX");
        cross_tenant.commit().await?;

        let mut own_tenant = begin_tenant(&state.db_pool, seed_b.org.id).await?;
        let own_in_tx = repo
            .find_by_id_and_organization_in_tx(own_tenant.executor(), role_b.id, seed_b.org.id)
            .await?;
        anyhow::ensure!(own_in_tx.is_some(), "own role must resolve in tenant tx");
        own_tenant.commit().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 044)"]
    async fn db_workspace_isolation_between_orgs() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let repo = PgWorkspaceRepository::new((*state.db_pool).clone());
        let ws_a = repo
            .create(Workspace::new(seed_a.org.id, "WS-A", None))
            .await?;
        let ws_b = repo
            .create(Workspace::new(seed_b.org.id, "WS-B", None))
            .await?;

        let (status, body) = authed_get(state.clone(), "/", &seed_a.token).await?;
        anyhow::ensure!(status == StatusCode::OK, "list status {status}");
        let arr = body
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("not an array: {body}"))?;
        anyhow::ensure!(
            arr.iter().any(|w| w["id"] == ws_a.id.to_string()),
            "own workspace missing"
        );
        anyhow::ensure!(
            !arr.iter().any(|w| w["id"] == ws_b.id.to_string()),
            "CROSS-ORG LEAK: {body}"
        );

        assert_cross_org_workspace_mutations_forbidden(
            &state,
            &seed_a.token,
            ws_b.id,
            &seed_b.token,
        )
        .await?;
        assert_tenant_guc_bound_and_not_leaked(&state, seed_a.org.id).await?;

        Ok(())
    }

    /// Seeds one workspace with a task, note, channel+message and file row.
    async fn seed_workspace_content(state: &AppState, seed: &Seed) -> anyhow::Result<uuid::Uuid> {
        let pool = (*state.db_pool).clone();
        let workspace = PgWorkspaceRepository::new(pool.clone())
            .create(Workspace::new(seed.org.id, "Export WS", None))
            .await?;
        let _task = PgTaskRepository::new(pool.clone())
            .create(Task::new(
                workspace.id,
                seed.org.id,
                seed.user_id,
                "Exportable task",
            ))
            .await?;
        let mut tenant = begin_tenant(&pool, seed.org.id).await?;
        let _note = PgNoteRepository::create_in_tx(
            tenant.executor(),
            &Note::new(workspace.id, seed.org.id, seed.user_id, "Exportable note"),
        )
        .await?;
        tenant.commit().await?;
        let channel = PgChannelRepository::new(pool.clone())
            .create(Channel::new(
                workspace.id,
                seed.org.id,
                "general",
                ChannelType::Public,
            ))
            .await?;
        // >100 rows per section: proves the export loops terminate and do not
        // truncate (offset-ignoring LIMIT queries made this an infinite loop).
        for i in 0..105 {
            let _message = PgMessageRepository::new(pool.clone())
                .create(Message::new(
                    channel.id,
                    seed.org.id,
                    seed.user_id,
                    &format!("msg-{i:03}"),
                ))
                .await?;
        }
        for i in 0..101 {
            let mut file = File::new(
                seed.org.id,
                seed.user_id,
                "text/plain".to_owned(),
                format!("file-{i:03}.txt"),
                42,
                format!("exports/file-{i:03}.txt"),
            );
            file.workspace_id = Some(workspace.id);
            file.checksum = Some("a".repeat(64));
            let _file = PgFileRepository::new(pool.clone()).create(file).await?;
        }
        Ok(workspace.id)
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_workspace_export_full_content_for_member() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let workspace_id = seed_workspace_content(&state, &seed).await?;

        let resp = ws_app(state.clone())
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(format!("/{workspace_id}/export"))
                    .header("Authorization", format!("Bearer {}", seed.token))
                    .body(Body::empty())?,
            )
            .await?;
        anyhow::ensure!(
            resp.status() == StatusCode::OK,
            "export status {}",
            resp.status()
        );
        let disposition = resp
            .headers()
            .get("content-disposition")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        anyhow::ensure!(
            disposition.contains(&format!("flora-workspace-{workspace_id}-export.json")),
            "missing export filename in disposition: {disposition}"
        );
        let body = json_body(resp).await;

        anyhow::ensure!(
            body["workspace"]["id"] == workspace_id.to_string(),
            "workspace mismatch: {body}"
        );
        anyhow::ensure!(
            body["organization_id"] == seed.org.id.to_string(),
            "organization mismatch: {body}"
        );
        anyhow::ensure!(
            body["members"]
                .as_array()
                .is_some_and(|m| m.iter().any(|x| x["user_id"] == seed.user_id.to_string())),
            "member row missing: {body}"
        );
        anyhow::ensure!(
            body["tasks"][0]["title"] == "Exportable task",
            "task missing: {body}"
        );
        anyhow::ensure!(
            body["notes"][0]["title"] == "Exportable note",
            "note missing: {body}"
        );
        anyhow::ensure!(
            body["channels"][0]["name"] == "general"
                && body["channels"][0]["messages"]
                    .as_array()
                    .is_some_and(|m| m.len() == 105)
                && body["channels"][0]["messages"][0]["content"] == "msg-000"
                && body["channels"][0]["messages"][104]["content"] == "msg-104",
            "channel messages incomplete or unordered: {body}"
        );
        anyhow::ensure!(
            body["files"].as_array().is_some_and(|f| f.len() == 101)
                && body["files"][0]["name"] == "file-000.txt"
                && body["files"][100]["name"] == "file-100.txt"
                && body["files"][0]["size_bytes"] == 42,
            "file metadata incomplete or unordered: {body}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_workspace_export_denied_for_non_member_and_cross_org() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let workspace_id = seed_workspace_content(&state, &seed_a).await?;

        // Member of another organization: workspace guard fails closed (422).
        let (status, _) = authed_get(
            state.clone(),
            &format!("/{workspace_id}/export"),
            &seed_b.token,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "cross-org export must be 422, got {status}"
        );

        // Same-org user without a membership row: 403 before any content.
        let pool = (*state.db_pool).clone();
        let outsider = PgUserRepository::new(pool.clone())
            .create(User::new(
                &format!("outsider-{}@example.test", uuid::Uuid::now_v7()),
                "Outsider",
            ))
            .await?;
        let jti = format!("jti-outsider-{}", uuid::Uuid::now_v7());
        let now = Utc::now();
        let _session = PgSessionRepository::new(pool)
            .create(Session {
                id: uuid::Uuid::now_v7(),
                user_id: outsider.id,
                organization_id: seed_a.org.id,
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
        let outsider_token = encode_token(
            &FloraClaims::new(
                outsider.id,
                jti,
                seed_a.org.id,
                &outsider.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        let (status, _) = authed_get(
            state.clone(),
            &format!("/{workspace_id}/export"),
            &outsider_token,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-member export must be 403, got {status}"
        );
        Ok(())
    }
}
