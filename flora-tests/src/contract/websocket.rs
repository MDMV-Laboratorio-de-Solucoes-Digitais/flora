//! DB-gated WebSocket handshake/session contract tests (cycle 014).

#[cfg(test)]
mod db_websocket {
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode},
        routing::get,
    };
    use chrono::{Duration, Utc};
    use flora_api::{
        routes::websocket::{verify_ws_session, websocket_handler},
        state::{AppState, oidc_transactions::OidcTransactionStore},
    };
    use flora_core::{
        config::Config,
        models::{Membership, Organization, Session, User},
        repositories::{
            PgFileRepository, PgMembershipRepository, PgMessageRepository,
            PgNotificationRepository, PgOrganizationRepository, PgRoleRepository,
            PgSessionRepository, PgTaskRepository, PgUserRepository, PgWorkspaceRepository,
        },
        services::{
            ChannelService, FileService, MessageService, NotificationService, OrganizationService,
            RbacService, SessionService, TaskService, WorkspaceService,
        },
        traits::{
            ChannelRepository, FileRepository, MembershipRepository, MessageRepository,
            NotificationRepository, OrganizationRepository, RoleRepository, SessionRepository,
            TaskRepository, UserRepository, WorkspaceRepository,
        },
        utils::jwt::{self, FloraClaims},
    };
    use sqlx::PgPool;
    use std::sync::Arc;
    use tower::ServiceExt;
    use uuid::Uuid;

    fn make_test_state(pool: PgPool, config: &Config) -> AppState {
        let _user_repo: Arc<dyn UserRepository + Send + Sync> =
            Arc::new(PgUserRepository::new(pool.clone()));
        let org_repo: Arc<dyn OrganizationRepository + Send + Sync> =
            Arc::new(PgOrganizationRepository::new(pool.clone()));
        let membership_repo: Arc<dyn MembershipRepository + Send + Sync> =
            Arc::new(PgMembershipRepository::new(pool.clone()));
        let role_repo: Arc<dyn RoleRepository + Send + Sync> =
            Arc::new(PgRoleRepository::new(pool.clone()));
        let session_repo: Arc<dyn SessionRepository + Send + Sync> =
            Arc::new(PgSessionRepository::new(pool.clone()));
        let workspace_repo: Arc<dyn WorkspaceRepository + Send + Sync> =
            Arc::new(PgWorkspaceRepository::new(pool.clone()));
        let channel_repo: Arc<dyn ChannelRepository + Send + Sync> = Arc::new(
            flora_core::repositories::PgChannelRepository::new(pool.clone()),
        );
        let message_repo: Arc<dyn MessageRepository + Send + Sync> =
            Arc::new(PgMessageRepository::new(pool.clone()));
        let task_repo: Arc<dyn TaskRepository + Send + Sync> =
            Arc::new(PgTaskRepository::new(pool.clone()));
        let file_repo: Arc<dyn FileRepository + Send + Sync> =
            Arc::new(PgFileRepository::new(pool.clone()));
        let notification_repo: Arc<dyn NotificationRepository + Send + Sync> =
            Arc::new(PgNotificationRepository::new(pool.clone()));

        AppState {
            db_pool: Arc::new(pool),
            config: Arc::new(config.clone()),
            rbac_service: Arc::new(RbacService::new(
                Arc::clone(&role_repo),
                Arc::clone(&membership_repo),
            )),
            session_service: Arc::new(SessionService::new(Arc::clone(&session_repo))),
            organization_service: Arc::new(OrganizationService::new(
                Arc::clone(&org_repo),
                Arc::clone(&membership_repo),
                Arc::clone(&role_repo),
            )),
            workspace_service: Arc::new(WorkspaceService::new(Arc::clone(&workspace_repo))),
            channel_service: Arc::new(ChannelService::new(Arc::clone(&channel_repo))),
            message_service: Arc::new(MessageService::new(Arc::clone(&message_repo))),
            task_service: Arc::new(TaskService::new(Arc::clone(&task_repo))),
            file_service: Arc::new(FileService::new(
                Arc::clone(&file_repo),
                Arc::new(config.storage.clone()),
            )),
            notification_service: Arc::new(NotificationService::new(Arc::clone(
                &notification_repo,
            ))),
            search_service: None,
            messaging_service: None,
            valkey: None,
            oidc_transactions: OidcTransactionStore::new(None),
            realtime_hub: flora_api::realtime::create_hub(),
            presence: Arc::new(flora_api::realtime::PresenceTracker::default()),
        }
    }

    /// Builds a fully wired `AppState` over an unconnected pool: no DB, seed or server.
    fn no_db_state(config: &Config) -> anyhow::Result<AppState> {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgresql://unused@localhost/unused")?;
        Ok(make_test_state(pool, config))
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
        flora_core::migrations::run_migrations(&pool).await?;
        let config = Config::default();
        let state = make_test_state(pool, &config);
        Ok(Some((state, config)))
    }

    async fn seed_user(state: &AppState, label: &str) -> anyhow::Result<User> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        user_repo
            .create(User::new(
                &format!("ws-{label}-{uniq}@example.test"),
                &format!("WS {label} User"),
            ))
            .await
            .map_err(anyhow::Error::from)
    }

    async fn seed_org(state: &AppState, label: &str) -> anyhow::Result<Organization> {
        let uniq = Uuid::now_v7().simple().to_string();
        let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
        org_repo
            .create(Organization::new(
                &format!("WS {label} {uniq}"),
                &format!("ws-{label}-{uniq}"),
            ))
            .await
            .map_err(anyhow::Error::from)
    }

    async fn seed_session(
        state: &AppState,
        user_id: Uuid,
        organization_id: Uuid,
        jti: &str,
        is_active: bool,
        expires_at: chrono::DateTime<Utc>,
    ) -> anyhow::Result<()> {
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let now = Utc::now();
        let _ = session_repo
            .create(Session {
                id: Uuid::now_v7(),
                user_id,
                organization_id,
                jti: jti.to_string(),
                refresh_token_id: None,
                id_token_hint: None,
                client_ip: None,
                user_agent: None,
                expires_at,
                last_activity_at: now,
                is_active,
                created_at: now,
                updated_at: now,
            })
            .await?;
        Ok(())
    }

    /// Seeds a role and membership so the session org has a real member.
    async fn seed_membership(
        state: &AppState,
        user_id: Uuid,
        organization_id: Uuid,
        label: &str,
    ) -> anyhow::Result<()> {
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let role = role_repo
            .create(flora_core::models::Role::new(
                organization_id,
                &format!("WS Member {label}"),
            ))
            .await?;
        let _ = membership_repo
            .create(Membership::new(user_id, organization_id, role.id))
            .await?;
        Ok(())
    }

    fn token_for(
        config: &Config,
        user_id: Uuid,
        jti: &str,
        organization_id: Uuid,
        email: &str,
    ) -> String {
        jwt::encode_token(
            &FloraClaims::new(
                user_id,
                jti.to_string(),
                organization_id,
                email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        )
    }

    fn ws_router(state: AppState) -> Router {
        Router::new()
            .route("/api/v1/ws", get(websocket_handler))
            .with_state(state)
    }

    async fn handshake_status(state: AppState, token: Option<&str>) -> anyhow::Result<StatusCode> {
        let router = ws_router(state);
        let mut builder = Request::builder()
            .method("GET")
            .uri("/api/v1/ws")
            .header("connection", "Upgrade")
            .header("upgrade", "websocket")
            .header("sec-websocket-version", "13")
            .header("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ==");
        if let Some(token) = token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        let request = builder.body(Body::empty())?;
        let response = ServiceExt::oneshot(router, request).await?;
        Ok(response.status())
    }

    async fn handshake_status_with_origin(
        state: AppState,
        token: Option<&str>,
        origin: Option<&str>,
    ) -> anyhow::Result<StatusCode> {
        let router = ws_router(state);
        let mut builder = Request::builder()
            .method("GET")
            .uri("/api/v1/ws")
            .header("connection", "Upgrade")
            .header("upgrade", "websocket")
            .header("sec-websocket-version", "13")
            .header("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ==");
        if let Some(origin) = origin {
            builder = builder.header("origin", origin);
        }
        if let Some(token) = token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        let request = builder.body(Body::empty())?;
        let response = ServiceExt::oneshot(router, request).await?;
        Ok(response.status())
    }

    async fn assert_tenant_guc_bound_and_not_leaked(
        state: &AppState,
        org_id: Uuid,
    ) -> anyhow::Result<()> {
        let mut tenant = flora_core::rls::begin_tenant(&state.db_pool, org_id).await?;
        let active: Option<String> =
            sqlx::query_scalar("SELECT current_setting('app.current_organization_id', true)")
                .fetch_one(tenant.executor())
                .await?;
        anyhow::ensure!(
            active.as_deref() == Some(&org_id.to_string()),
            "expected tenant GUC {org_id}, got {active:?}"
        );
        tenant.commit().await?;
        let leaked: Option<String> = sqlx::query_scalar(
            "SELECT NULLIF(current_setting('app.current_organization_id', true), '')",
        )
        .fetch_one(&*state.db_pool)
        .await?;
        anyhow::ensure!(
            leaked.is_none(),
            "tenant GUC leaked across pool: {leaked:?}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 014)"]
    async fn db_ws_valid_session_accepted() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "valid").await?;
        let org = seed_org(&state, "valid").await?;
        seed_membership(&state, user.id, org.id, "valid").await?;
        assert_tenant_guc_bound_and_not_leaked(&state, org.id).await?;
        let jti = format!("jti-ws-valid-{}", Uuid::now_v7());
        seed_session(
            &state,
            user.id,
            org.id,
            &jti,
            true,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        let token = token_for(&config, user.id, &jti, org.id, &user.email);

        let status = handshake_status(state, Some(&token)).await?;
        anyhow::ensure!(
            status == StatusCode::SWITCHING_PROTOCOLS || status == StatusCode::UPGRADE_REQUIRED,
            "expected 101 (or 426 when auth passed but upgrade extraction is not available in test harness), got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_ws_session_without_membership_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "no-membership").await?;
        let org = seed_org(&state, "no-membership").await?;
        let jti = format!("jti-ws-no-membership-{}", Uuid::now_v7());
        seed_session(
            &state,
            user.id,
            org.id,
            &jti,
            true,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        let token = token_for(&config, user.id, &jti, org.id, &user.email);

        let status = handshake_status(state, Some(&token)).await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "expected 403 when the session has no membership, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_ws_membership_revoked_after_handshake_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "membership-revoked").await?;
        let org = seed_org(&state, "membership-revoked").await?;
        seed_membership(&state, user.id, org.id, "membership-revoked").await?;
        let jti = format!("jti-ws-membership-revoked-{}", Uuid::now_v7());
        seed_session(
            &state,
            user.id,
            org.id,
            &jti,
            true,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        let token = token_for(&config, user.id, &jti, org.id, &user.email);

        verify_ws_session(&token, &state, user.id, org.id)
            .await
            .map_err(|status| anyhow::anyhow!("live session rejected with {status}"))?;

        let _ = sqlx::query("DELETE FROM memberships WHERE user_id = $1 AND organization_id = $2")
            .bind(user.id)
            .bind(org.id)
            .execute(&*state.db_pool)
            .await?;

        let status = verify_ws_session(&token, &state, user.id, org.id).await;
        anyhow::ensure!(
            status == Err(StatusCode::FORBIDDEN),
            "expected 403 after membership revocation, got {status:?}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 014)"]
    async fn db_ws_revoked_session_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "revoked").await?;
        let org = seed_org(&state, "revoked").await?;
        let jti = format!("jti-ws-revoked-{}", Uuid::now_v7());
        seed_session(
            &state,
            user.id,
            org.id,
            &jti,
            false,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        let token = token_for(&config, user.id, &jti, org.id, &user.email);

        let status = handshake_status(state, Some(&token)).await?;
        anyhow::ensure!(
            status == StatusCode::UNAUTHORIZED,
            "expected 401, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 125)"]
    async fn db_ws_revoked_after_connect_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "revoked-after-connect").await?;
        let org = seed_org(&state, "revoked-after-connect").await?;
        seed_membership(&state, user.id, org.id, "revoked-after-connect").await?;
        let jti = format!("jti-ws-revoked-after-connect-{}", Uuid::now_v7());
        seed_session(
            &state,
            user.id,
            org.id,
            &jti,
            true,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        let token = token_for(&config, user.id, &jti, org.id, &user.email);

        verify_ws_session(&token, &state, user.id, org.id)
            .await
            .map_err(|status| anyhow::anyhow!("live session rejected with {status}"))?;

        let revoked = state.session_service.revoke_session(&jti).await?;
        anyhow::ensure!(revoked, "seeded session was not revoked");

        let status = verify_ws_session(&token, &state, user.id, org.id).await;
        anyhow::ensure!(
            status == Err(StatusCode::UNAUTHORIZED),
            "expected 401 after revocation, got {status:?}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 014)"]
    async fn db_ws_expired_session_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "expired").await?;
        let org = seed_org(&state, "expired").await?;
        let jti = format!("jti-ws-expired-{}", Uuid::now_v7());
        seed_session(
            &state,
            user.id,
            org.id,
            &jti,
            true,
            Utc::now() - Duration::seconds(1),
        )
        .await?;
        let token = token_for(&config, user.id, &jti, org.id, &user.email);

        let status = handshake_status(state, Some(&token)).await?;
        anyhow::ensure!(
            status == StatusCode::UNAUTHORIZED,
            "expected 401, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 014)"]
    async fn db_ws_missing_session_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "missing").await?;
        let org = seed_org(&state, "missing").await?;
        let jti = format!("jti-ws-missing-{}", Uuid::now_v7());
        let token = token_for(&config, user.id, &jti, org.id, &user.email);

        let status = handshake_status(state, Some(&token)).await?;
        anyhow::ensure!(
            status == StatusCode::UNAUTHORIZED,
            "expected 401, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 014)"]
    async fn db_ws_user_mismatch_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "user-a").await?;
        let other_user = seed_user(&state, "user-b").await?;
        let org = seed_org(&state, "user-mismatch").await?;
        let jti = format!("jti-ws-user-mismatch-{}", Uuid::now_v7());
        seed_session(
            &state,
            other_user.id,
            org.id,
            &jti,
            true,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        let token = token_for(&config, user.id, &jti, org.id, &user.email);

        let status = handshake_status(state, Some(&token)).await?;
        anyhow::ensure!(
            status == StatusCode::UNAUTHORIZED,
            "expected 401, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 014)"]
    async fn db_ws_org_mismatch_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "org-a").await?;
        let org = seed_org(&state, "org-a").await?;
        let other_org = seed_org(&state, "org-b").await?;
        let jti = format!("jti-ws-org-mismatch-{}", Uuid::now_v7());
        seed_session(
            &state,
            user.id,
            other_org.id,
            &jti,
            true,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        let token = token_for(&config, user.id, &jti, org.id, &user.email);

        let status = handshake_status(state, Some(&token)).await?;
        anyhow::ensure!(
            status == StatusCode::UNAUTHORIZED,
            "expected 401, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 014)"]
    async fn db_ws_nil_org_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let user = seed_user(&state, "nil-org").await?;
        let jti = format!("jti-ws-nil-org-{}", Uuid::now_v7());
        seed_session(
            &state,
            user.id,
            Uuid::nil(),
            &jti,
            true,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        let token = token_for(&config, user.id, &jti, Uuid::nil(), &user.email);

        let status = handshake_status(state, Some(&token)).await?;
        anyhow::ensure!(
            status == StatusCode::UNAUTHORIZED,
            "expected 401, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 014)"]
    async fn db_ws_missing_token_rejected() -> anyhow::Result<()> {
        let Some((state, _config)) = db_state().await? else {
            return Ok(());
        };

        let status = handshake_status(state, None).await?;
        anyhow::ensure!(
            status == StatusCode::UNAUTHORIZED,
            "expected 401, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    async fn ws_disallowed_origin_is_403_without_db() -> anyhow::Result<()> {
        let config = Config::default();
        let state = no_db_state(&config)?;
        let status =
            handshake_status_with_origin(state, None, Some("https://evil.example")).await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "expected 403, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    async fn ws_allowed_origin_passes_guard_then_fails_auth_without_db() -> anyhow::Result<()> {
        let mut config = Config::default();
        config.app.cors_origins.push("tauri://localhost".to_owned());
        let state = no_db_state(&config)?;
        let status = handshake_status_with_origin(state, None, Some("tauri://localhost")).await?;
        anyhow::ensure!(
            status == StatusCode::UNAUTHORIZED,
            "expected 401, got {status}"
        );
        Ok(())
    }

    /// Seeds a member (user+org+membership+session) with explicit role permissions.
    async fn seed_member_ws(
        state: &AppState,
        config: &Config,
        label: &str,
        permissions: serde_json::Value,
    ) -> anyhow::Result<(User, Organization, String)> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let user = user_repo
            .create(User::new(
                &format!("ws181-{label}-{uniq}@example.test"),
                "WS 181 User",
            ))
            .await?;
        let org = org_repo
            .create(Organization::new(
                &format!("WS181 {label} {uniq}"),
                &format!("ws181-{label}-{uniq}"),
            ))
            .await?;
        let mut role = flora_core::models::Role::new(org.id, "Actor181");
        role.permissions = permissions;
        let role = role_repo.create(role).await?;
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
            .await?;
        let jti = format!("jti-ws181-{}", Uuid::now_v7());
        seed_session(
            state,
            user.id,
            org.id,
            &jti,
            true,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        Ok((
            user.clone(),
            org.clone(),
            token_for(config, user.id, &jti, org.id, &user.email),
        ))
    }

    /// Seeds an additional member in an existing org (same role permissions).
    async fn seed_extra_member_ws(
        state: &AppState,
        config: &Config,
        org_id: Uuid,
        label: &str,
        permissions: serde_json::Value,
    ) -> anyhow::Result<String> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let user = user_repo
            .create(User::new(
                &format!("ws181-{label}-{uniq}@example.test"),
                "WS 181 Extra",
            ))
            .await?;
        let mut role = flora_core::models::Role::new(org_id, "Actor181X");
        role.permissions = permissions;
        let role = role_repo.create(role).await?;
        let _ = membership_repo
            .create(Membership::new(user.id, org_id, role.id))
            .await?;
        let jti = format!("jti-ws181x-{}", Uuid::now_v7());
        seed_session(
            state,
            user.id,
            org_id,
            &jti,
            true,
            Utc::now() + Duration::seconds(3600),
        )
        .await?;
        Ok(token_for(config, user.id, &jti, org_id, &user.email))
    }

    async fn send_and_collect(
        addr: std::net::SocketAddr,
        token: &str,
        channel_id: Uuid,
        content: &str,
    ) -> anyhow::Result<String> {
        use futures_util::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::{
            Message as WsMessage, client::IntoClientRequest, http::HeaderValue,
        };
        let url = format!("ws://{addr}/api/v1/ws");
        let mut request = url
            .into_client_request()
            .map_err(|e| anyhow::anyhow!("bad ws request: {e}"))?;
        let _ = request.headers_mut().insert(
            "Authorization",
            HeaderValue::from_str(&format!("Bearer {token}"))
                .map_err(|_| anyhow::anyhow!("bad auth header"))?,
        );
        let (mut socket, _response) = tokio_tungstenite::connect_async(request)
            .await
            .map_err(|e| anyhow::anyhow!("ws connect failed: {e}"))?;
        let payload = serde_json::json!({
            "type": "SendMessage",
            "payload": { "channel_id": channel_id, "content": content, "thread_id": null }
        });
        socket
            .send(WsMessage::Text(payload.to_string().into()))
            .await
            .map_err(|e| anyhow::anyhow!("ws send failed: {e}"))?;
        let mut collected = String::new();
        let deadline = tokio::time::Instant::now() + tokio::time::Duration::from_secs(5);
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            match tokio::time::timeout(remaining, socket.next()).await {
                Ok(Some(Ok(WsMessage::Text(text)))) => {
                    // Presence broadcasts can arrive before the direct
                    // response; keep reading until the expected frame.
                    collected.push_str(&text);
                    if collected.contains("FORBIDDEN") || collected.contains("MessageSent") {
                        break;
                    }
                }
                Ok(Some(Ok(_))) => {}
                Ok(None | Some(Err(_))) | Err(_) => break,
            }
        }
        let _ = socket.close(None).await;
        Ok(collected)
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 181)"]
    async fn db_ws_send_message_requires_write_permission() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (_viewer, org, viewer_token) = seed_member_ws(
            &state,
            &config,
            "viewer",
            serde_json::json!(["message:read"]),
        )
        .await?;
        let writer_token = seed_extra_member_ws(
            &state,
            &config,
            org.id,
            "writer",
            serde_json::json!(["message:write"]),
        )
        .await?;

        let uniq = Uuid::now_v7().simple().to_string();
        let ws_id = Uuid::now_v7();
        let channel_id = Uuid::now_v7();
        let _ = sqlx::query("INSERT INTO workspaces (id, organization_id, name) VALUES ($1,$2,$3)")
            .bind(ws_id)
            .bind(org.id)
            .bind(format!("WS181 {uniq}"))
            .execute(state.db_pool.as_ref())
            .await?;
        let _ = sqlx::query(
            "INSERT INTO channels (id, workspace_id, organization_id, name, type)
             VALUES ($1,$2,$3,$4,$5)",
        )
        .bind(channel_id)
        .bind(ws_id)
        .bind(org.id)
        .bind("ws181")
        .bind("Public")
        .execute(state.db_pool.as_ref())
        .await?;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let server_state = state.clone();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, ws_router(server_state)).await;
        });

        // Viewer over WebSocket: FORBIDDEN error frame, nothing persisted (181).
        let denied = send_and_collect(addr, &viewer_token, channel_id, "intrusa").await?;
        anyhow::ensure!(
            denied.contains("FORBIDDEN") && denied.contains("Insufficient permissions"),
            "viewer ws must be denied forbidden: {denied}"
        );
        let persisted: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM messages WHERE channel_id = $1")
                .bind(channel_id)
                .fetch_one(state.db_pool.as_ref())
                .await?;
        anyhow::ensure!(persisted == 0, "viewer ws message must not persist");

        // Writer over WebSocket: message event frame and a persisted row.
        let allowed = send_and_collect(addr, &writer_token, channel_id, "permitida").await?;
        anyhow::ensure!(
            allowed.contains("MessageSent"),
            "writer ws must be saved: {allowed}"
        );
        let persisted: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM messages WHERE channel_id = $1")
                .bind(channel_id)
                .fetch_one(state.db_pool.as_ref())
                .await?;
        anyhow::ensure!(persisted == 1, "writer ws message must persist");

        server.abort();
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (spec 217)"]
    #[expect(
        clippy::too_many_lines,
        reason = "single-scenario contract mirroring the existing ws181 setup shape"
    )]
    async fn db_ws_broadcast_carries_sender_name() -> anyhow::Result<()> {
        // Spec 217: the realtime broadcast enrichment resolves the author
        // inside a tenant transaction, so subscribers receive sender_name
        // (and the lookup would still work under the flora_app pool).
        use futures_util::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::{
            Message as WsMessage, client::IntoClientRequest, http::HeaderValue,
        };
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (_subscriber, org, subscriber_token) = seed_member_ws(
            &state,
            &config,
            "subscriber",
            serde_json::json!(["message:read", "message:write"]),
        )
        .await?;
        let writer_token = seed_extra_member_ws(
            &state,
            &config,
            org.id,
            "writer",
            serde_json::json!(["message:write"]),
        )
        .await?;

        let uniq = Uuid::now_v7().simple().to_string();
        let ws_id = Uuid::now_v7();
        let channel_id = Uuid::now_v7();
        let _ = sqlx::query("INSERT INTO workspaces (id, organization_id, name) VALUES ($1,$2,$3)")
            .bind(ws_id)
            .bind(org.id)
            .bind(format!("WS217 {uniq}"))
            .execute(state.db_pool.as_ref())
            .await?;
        let _ = sqlx::query(
            "INSERT INTO channels (id, workspace_id, organization_id, name, type)
             VALUES ($1,$2,$3,$4,$5)",
        )
        .bind(channel_id)
        .bind(ws_id)
        .bind(org.id)
        .bind("ws217")
        .bind("Public")
        .execute(state.db_pool.as_ref())
        .await?;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let server_state = state.clone();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, ws_router(server_state)).await;
        });

        // Subscriber socket: connect and subscribe before the writer sends.
        let url = format!("ws://{addr}/api/v1/ws");
        let mut request = url
            .into_client_request()
            .map_err(|e| anyhow::anyhow!("bad ws request: {e}"))?;
        let _ = request.headers_mut().insert(
            "Authorization",
            HeaderValue::from_str(&format!("Bearer {subscriber_token}"))
                .map_err(|_| anyhow::anyhow!("bad auth header"))?,
        );
        let (mut subscriber_socket, _response) = tokio_tungstenite::connect_async(request)
            .await
            .map_err(|e| anyhow::anyhow!("subscriber connect failed: {e}"))?;
        let subscribe = serde_json::json!({
            "type": "Subscribe",
            "payload": { "channel_id": channel_id }
        });
        subscriber_socket
            .send(WsMessage::Text(subscribe.to_string().into()))
            .await
            .map_err(|e| anyhow::anyhow!("subscribe send failed: {e}"))?;
        // Deterministic sync (ACR low): wait for the Subscribed ack, which the
        // server sends only after registering the subscription — no sleep race.
        let mut acked = String::new();
        let ack_deadline = tokio::time::Instant::now() + tokio::time::Duration::from_secs(5);
        loop {
            let remaining = ack_deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            match tokio::time::timeout(remaining, subscriber_socket.next()).await {
                Ok(Some(Ok(WsMessage::Text(text)))) => {
                    acked.push_str(&text);
                    if acked.contains("Subscribed") {
                        break;
                    }
                }
                Ok(Some(Ok(_))) => {}
                Ok(None | Some(Err(_))) | Err(_) => break,
            }
        }
        anyhow::ensure!(
            acked.contains("Subscribed"),
            "subscriber must be acked before the writer sends: {acked}"
        );

        let sent =
            send_and_collect(addr, &writer_token, channel_id, "broadcast-author-check").await?;
        anyhow::ensure!(
            sent.contains("MessageSent"),
            "writer ws must be saved: {sent}"
        );

        let mut collected = String::new();
        let deadline = tokio::time::Instant::now() + tokio::time::Duration::from_secs(5);
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            match tokio::time::timeout(remaining, subscriber_socket.next()).await {
                Ok(Some(Ok(WsMessage::Text(text)))) => {
                    collected.push_str(&text);
                    if collected.contains("broadcast-author-check") {
                        break;
                    }
                }
                Ok(Some(Ok(_))) => {}
                Ok(None | Some(Err(_))) | Err(_) => break,
            }
        }
        let _ = subscriber_socket.close(None).await;
        server.abort();
        anyhow::ensure!(
            collected.contains("broadcast-author-check"),
            "subscriber must receive the broadcast: {collected}"
        );
        anyhow::ensure!(
            collected.contains("WS 181 Extra"),
            "broadcast must carry the sender display name: {collected}"
        );
        Ok(())
    }
}
