//! Contract tests for the `/auth` endpoints.

#[cfg(test)]
use axum::http::StatusCode;
#[cfg(test)]
use flora_api::routes::auth::create_auth_router;
#[cfg(test)]
use flora_api::state::AppState;
#[cfg(test)]
use flora_api::state::oidc_transactions::OidcTransactionStore;
#[cfg(test)]
use flora_core::config::Config;
#[cfg(test)]
use flora_core::repositories::{
    PgChannelRepository, PgFileRepository, PgMembershipRepository, PgMessageRepository,
    PgNotificationRepository, PgOrganizationRepository, PgRoleRepository, PgSessionRepository,
    PgTaskRepository, PgUserRepository, PgWorkspaceRepository,
};
#[cfg(test)]
use flora_core::services::{
    ChannelService, FileService, MessageService, NotificationService, OrganizationService,
    RbacService, SessionService, TaskService, WorkspaceService,
};
#[cfg(test)]
use flora_core::traits::{
    ChannelRepository, FileRepository, MembershipRepository, MessageRepository,
    NotificationRepository, OrganizationRepository, RoleRepository, SessionRepository,
    TaskRepository, WorkspaceRepository,
};
#[cfg(test)]
use sqlx::PgPool;
#[cfg(test)]
use std::sync::Arc;
#[cfg(test)]
use tower::ServiceExt;

#[cfg(test)]
use crate::oidc_mock::MockOidcIdpServer;

/// Starts a mock OP and returns a config whose issuer points at it (login needs discovery).
#[cfg(test)]
async fn mock_idp_config() -> anyhow::Result<(MockOidcIdpServer, Config)> {
    let idp = MockOidcIdpServer::start("flora@localhost", "contract-secret").await?;
    let mut config = Config::default();
    idp.issuer_url().clone_into(&mut config.oidc.issuer_url);
    Ok((idp, config))
}

#[cfg(test)]
pub(crate) fn make_test_state(pool: PgPool, config: &Config) -> AppState {
    let user_repo: Arc<dyn flora_core::traits::UserRepository + Send + Sync> =
        Arc::new(PgUserRepository::new(pool.clone()));
    let _user_repo = user_repo; // suppress unused warning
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
    let channel_repo: Arc<dyn ChannelRepository + Send + Sync> =
        Arc::new(PgChannelRepository::new(pool.clone()));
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
        notification_service: Arc::new(NotificationService::new(Arc::clone(&notification_repo))),
        search_service: None,
        messaging_service: None,
        valkey: None,
        oidc_transactions: OidcTransactionStore::new(None),
        realtime_hub: flora_api::realtime::create_hub(),
        presence: Arc::new(flora_api::realtime::PresenceTracker::default()),
    }
}

/// Contract test for `GET /auth/login`.
///
/// Verifies the endpoint returns a 200 OK with a JSON body containing:
/// - `authorization_url`: a valid OIDC authorize URL with correct issuer,
///   `client_id`, `response_type`, scope, `redirect_uri`, and PKCE parameters.
/// - `state`: the generated OAuth state bound to a stored transaction.
/// - `next_step`: the string `"redirect_user_to_authorization_url"`.
#[tokio::test]
async fn test_auth_login_returns_oidc_url() -> anyhow::Result<()> {
    let (_idp, config) = mock_idp_config().await?;
    let pool = PgPool::connect_lazy("postgresql://localhost/flora_test")?;
    let state = make_test_state(pool, &config);
    let router = axum::Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let request = http::Request::builder()
        .uri("/auth/login")
        .body(axum::body::Body::empty())?;

    let response = ServiceExt::oneshot(router, request).await?;
    assert_eq!(response.status(), StatusCode::OK);
    let set_cookie = response
        .headers()
        .get(http::header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    assert!(
        set_cookie.contains("flora_oidc_state="),
        "login must set the state cookie, got: {set_cookie:?}"
    );
    assert!(set_cookie.contains("HttpOnly"), "{set_cookie}");
    assert!(set_cookie.contains("SameSite=Lax"), "{set_cookie}");

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    let body: serde_json::Value = serde_json::from_slice(&body_bytes)?;

    let auth_url = body
        .get("authorization_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("missing authorization_url in response"))?;
    let state_param = body
        .get("state")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("missing state in response"))?;
    let next_step = body
        .get("next_step")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("missing next_step in response"))?;

    let parsed = url::Url::parse(auth_url)?;
    let pairs: std::collections::HashMap<String, String> =
        parsed.query_pairs().into_owned().collect();

    assert_eq!(parsed.path(), "/oauth/v2/authorize");
    assert_eq!(
        pairs.get("client_id").map(String::as_str),
        Some("flora@localhost")
    );
    assert_eq!(pairs.get("response_type").map(String::as_str), Some("code"));
    assert_eq!(
        pairs.get("scope").map(String::as_str),
        Some("openid profile email")
    );
    assert_eq!(
        pairs.get("redirect_uri").map(String::as_str),
        Some("http://localhost:3000/api/v1/auth/callback")
    );
    assert_eq!(pairs.get("state").map(String::as_str), Some(state_param));
    assert!(
        pairs.contains_key("code_challenge"),
        "missing code_challenge"
    );
    assert_eq!(
        pairs.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );
    assert_eq!(next_step, "redirect_user_to_authorization_url");

    Ok(())
}

/// Contract test for `GET /auth/login` with custom `redirect_uri` query parameter.
///
/// Verifies that when a `redirect_uri` is provided, it is reflected in the
/// returned authorization URL and PKCE parameters are present.
#[tokio::test]
async fn test_auth_login_with_redirect_uri() -> anyhow::Result<()> {
    let (_idp, mut config) = mock_idp_config().await?;
    config
        .oidc
        .allowed_redirect_uris
        .push("https://app.example.com/callback".to_owned());
    let pool = PgPool::connect_lazy("postgresql://localhost/flora_test")?;
    let state = make_test_state(pool, &config);
    let router = axum::Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let request = http::Request::builder()
        .uri("/auth/login?redirect_uri=https%3A%2F%2Fapp.example.com%2Fcallback")
        .body(axum::body::Body::empty())?;

    let response = ServiceExt::oneshot(router, request).await?;
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    let body: serde_json::Value = serde_json::from_slice(&body_bytes)?;

    let auth_url = body
        .get("authorization_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("missing authorization_url in response"))?;
    let parsed = url::Url::parse(auth_url)?;
    let pairs: std::collections::HashMap<String, String> =
        parsed.query_pairs().into_owned().collect();

    assert_eq!(
        pairs.get("redirect_uri").map(String::as_str),
        Some("https://app.example.com/callback")
    );
    assert!(pairs.contains_key("state"));
    assert!(pairs.contains_key("code_challenge"));
    assert_eq!(
        pairs.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );

    Ok(())
}

/// Contract test for `GET /auth/login` with unencoded `redirect_uri` query parameter.
///
/// Verifies that Axum's Query extractor correctly decodes the `redirect_uri`
/// and includes it in the authorization URL.
#[tokio::test]
async fn test_auth_login_with_unencoded_redirect_uri() -> anyhow::Result<()> {
    let (_idp, mut config) = mock_idp_config().await?;
    config
        .oidc
        .allowed_redirect_uris
        .push("https://app.example.com/callback".to_owned());
    let pool = PgPool::connect_lazy("postgresql://localhost/flora_test")?;
    let state = make_test_state(pool, &config);
    let router = axum::Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let request = http::Request::builder()
        .uri("/auth/login?redirect_uri=https://app.example.com/callback")
        .body(axum::body::Body::empty())?;

    let response = ServiceExt::oneshot(router, request).await?;
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    let body: serde_json::Value = serde_json::from_slice(&body_bytes)?;

    let auth_url = body
        .get("authorization_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("missing authorization_url in response"))?;
    let parsed = url::Url::parse(auth_url)?;
    let pairs: std::collections::HashMap<String, String> =
        parsed.query_pairs().into_owned().collect();

    assert_eq!(
        pairs.get("redirect_uri").map(String::as_str),
        Some("https://app.example.com/callback")
    );
    assert!(pairs.contains_key("state"));
    assert!(pairs.contains_key("code_challenge"));
    assert_eq!(
        pairs.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );

    Ok(())
}

/// Callback without authorization code must be rejected.
#[tokio::test]
async fn test_auth_callback_rejects_missing_code() -> anyhow::Result<()> {
    let config = Config::default();
    let pool = PgPool::connect_lazy("postgresql://localhost/flora_test")?;
    let state = make_test_state(pool, &config);
    let router = axum::Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let request = http::Request::builder()
        .uri("/auth/callback?state=test-state")
        .body(axum::body::Body::empty())?;

    let response = ServiceExt::oneshot(router, request).await?;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

/// Callback without state must be rejected.
#[tokio::test]
async fn test_auth_callback_rejects_missing_state() -> anyhow::Result<()> {
    let config = Config::default();
    let pool = PgPool::connect_lazy("postgresql://localhost/flora_test")?;
    let state = make_test_state(pool, &config);
    let router = axum::Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let request = http::Request::builder()
        .uri("/auth/callback?code=test-code")
        .body(axum::body::Body::empty())?;

    let response = ServiceExt::oneshot(router, request).await?;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

/// Callback with unknown/invalid state must be rejected.
#[tokio::test]
async fn test_auth_callback_rejects_invalid_state() -> anyhow::Result<()> {
    let config = Config::default();
    let pool = PgPool::connect_lazy("postgresql://localhost/flora_test")?;
    let state = make_test_state(pool, &config);
    let router = axum::Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let request = http::Request::builder()
        .uri("/auth/callback?code=test-code&state=does-not-exist")
        .body(axum::body::Body::empty())?;

    let response = ServiceExt::oneshot(router, request).await?;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

/// Callback with reused state must be rejected (single-use transaction).
#[tokio::test]
async fn test_auth_callback_rejects_reused_state() -> anyhow::Result<()> {
    let config = Config::default();
    let pool = PgPool::connect_lazy("postgresql://localhost/flora_test")?;
    let state = make_test_state(pool, &config);
    let oauth_state = "reused-state-test";
    state
        .oidc_transactions
        .store(
            oauth_state,
            flora_api::state::oidc_transactions::OidcTransaction {
                code_verifier: "verifier".to_string(),
                redirect_uri: "http://localhost:3000/api/v1/auth/callback".to_string(),
                nonce: "test-nonce".to_string(),
            },
        )
        .await?;

    // Simulate first use consuming the transaction.
    let first = state.oidc_transactions.consume(oauth_state).await?;
    assert!(
        first.is_some(),
        "stored transaction should be consumable once"
    );

    let router = axum::Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let request = http::Request::builder()
        .uri(format!("/auth/callback?code=test-code&state={oauth_state}"))
        .body(axum::body::Body::empty())?;

    let response = ServiceExt::oneshot(router, request).await?;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

/// `POST /auth/select-organization` without Bearer token must be rejected.
#[cfg(test)]
#[tokio::test]
async fn test_select_organization_rejects_missing_auth() -> anyhow::Result<()> {
    let config = Config::default();
    let pool = PgPool::connect_lazy("postgresql://localhost/flora_test")?;
    let state = make_test_state(pool, &config);
    let router = axum::Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let request = http::Request::builder()
        .method("POST")
        .uri("/auth/select-organization")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            r#"{"organization_id":"11111111-1111-1111-1111-111111111111"}"#,
        ))?;

    let response = ServiceExt::oneshot(router, request).await?;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

/// DB-backed select-organization tests (cycle 009).
///
/// Run explicitly with:
/// `FLORA_DATABASE__POSTGRES_URL=postgresql://... cargo test -p flora-tests contract::auth::db_ -- --ignored`
/// CI can run them in a Postgres-enabled job.
#[cfg(test)]
mod db_select_organization {
    use super::*;
    use ::chrono::{Duration, Utc};
    use flora_core::models::{Membership, Organization, Role, Session, User};
    use flora_core::repositories::{
        PgMembershipRepository, PgOrganizationRepository, PgRoleRepository, PgSessionRepository,
        PgUserRepository,
    };
    use flora_core::traits::{
        MembershipRepository, OrganizationRepository, RoleRepository, SessionRepository,
        UserRepository,
    };
    use uuid::Uuid;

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

    async fn seed_user_org_role(state: &AppState) -> anyhow::Result<(User, Organization, Role)> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());

        let user = user_repo
            .create(User::new(
                &format!("selorg-{uniq}@example.test"),
                "SelectOrg Test User",
            ))
            .await?;
        let org = org_repo
            .create(Organization::new(
                &format!("SelectOrg {uniq}"),
                &format!("selorg-{uniq}"),
            ))
            .await?;
        let role = role_repo.create(Role::new(org.id, "Member")).await?;
        Ok((user, org, role))
    }

    async fn seed_session(
        state: &AppState,
        user: &User,
        jti: &str,
        active: bool,
        session_user_id: Uuid,
    ) -> anyhow::Result<()> {
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let now = Utc::now();
        let _ = session_repo
            .create(Session {
                id: Uuid::now_v7(),
                user_id: session_user_id,
                organization_id: Uuid::nil(),
                jti: jti.to_string(),
                refresh_token_id: None,
                id_token_hint: None,
                client_ip: None,
                user_agent: None,
                expires_at: now + Duration::seconds(3600),
                last_activity_at: now,
                is_active: active,
                created_at: now,
                updated_at: now,
            })
            .await?;
        let _ = user;
        Ok(())
    }

    async fn select_org_request(
        router: axum::Router,
        token: &str,
        organization_id: Uuid,
    ) -> anyhow::Result<axum::response::Response> {
        let request = http::Request::builder()
            .method("POST")
            .uri("/auth/select-organization")
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {token}"))
            .body(axum::body::Body::from(format!(
                "{{\"organization_id\":\"{organization_id}\"}}"
            )))?;
        Ok(ServiceExt::oneshot(router, request).await?)
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 009)"]
    async fn db_select_organization_success_rotates_session() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, role) = seed_user_org_role(&state).await?;
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
            .await?;

        let old_jti = format!("jti-{}", Uuid::now_v7());
        seed_session(&state, &user, &old_jti, true, user.id).await?;

        let token = flora_core::utils::jwt::encode_token(
            &flora_core::utils::jwt::FloraClaims::new(
                user.id,
                old_jti.clone(),
                Uuid::nil(),
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state.clone());

        let response = select_org_request(router, &token, org.id).await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
        let json: serde_json::Value = serde_json::from_slice(&body)?;
        assert_eq!(json["organization_id"], org.id.to_string());
        assert_eq!(json["user_id"], user.id.to_string());
        let new_token = json["session_token"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing session_token"))?;
        let claims = flora_core::utils::jwt::decode_token(new_token, &config.app.jwt_secret)?;
        assert_eq!(claims.org_id(), org.id);
        assert_ne!(claims.jti, old_jti);

        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let old = session_repo.find_by_jti(&old_jti).await?;
        assert!(old.is_some_and(|s| !s.is_active));
        let new = session_repo.find_by_jti(&claims.jti).await?;
        assert!(new.is_some_and(|s| s.is_active && s.organization_id == org.id));

        let mut tenant = flora_core::rls::begin_tenant(&state.db_pool, org.id).await?;
        let active: Option<String> =
            sqlx::query_scalar("SELECT current_setting('app.current_organization_id', true)")
                .fetch_one(tenant.executor())
                .await?;
        anyhow::ensure!(
            active.as_deref() == Some(&org.id.to_string()),
            "expected tenant GUC {}, got {active:?}",
            org.id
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
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 009)"]
    async fn db_select_organization_rejects_non_member() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, _role) = seed_user_org_role(&state).await?;
        let jti = format!("jti-{}", Uuid::now_v7());
        seed_session(&state, &user, &jti, true, user.id).await?;

        let token = flora_core::utils::jwt::encode_token(
            &flora_core::utils::jwt::FloraClaims::new(
                user.id,
                jti,
                Uuid::nil(),
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state);

        let response = select_org_request(router, &token, org.id).await?;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 009)"]
    async fn db_select_organization_rejects_missing_session() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, role) = seed_user_org_role(&state).await?;
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
            .await?;

        let jti = format!("jti-missing-{}", Uuid::now_v7());
        let token = flora_core::utils::jwt::encode_token(
            &flora_core::utils::jwt::FloraClaims::new(
                user.id,
                jti,
                Uuid::nil(),
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state);

        let response = select_org_request(router, &token, org.id).await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 009)"]
    async fn db_select_organization_rejects_inactive_session() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, role) = seed_user_org_role(&state).await?;
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
            .await?;

        let jti = format!("jti-inactive-{}", Uuid::now_v7());
        seed_session(&state, &user, &jti, false, user.id).await?;
        let token = flora_core::utils::jwt::encode_token(
            &flora_core::utils::jwt::FloraClaims::new(
                user.id,
                jti,
                Uuid::nil(),
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state);

        let response = select_org_request(router, &token, org.id).await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 009)"]
    async fn db_select_organization_rejects_mismatched_session_user() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, role) = seed_user_org_role(&state).await?;
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
            .await?;

        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let other_user = user_repo
            .create(User::new(
                &format!("selorg-other-{uniq}@example.test"),
                "Other Session User",
            ))
            .await?;

        let jti = format!("jti-mismatch-{}", Uuid::now_v7());
        seed_session(&state, &user, &jti, true, other_user.id).await?;
        let token = flora_core::utils::jwt::encode_token(
            &flora_core::utils::jwt::FloraClaims::new(
                user.id,
                jti,
                Uuid::nil(),
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state);

        let response = select_org_request(router, &token, org.id).await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        Ok(())
    }
}

/// DB-backed session-authority tests (cycle 012).
///
/// Run explicitly with:
/// `FLORA_DATABASE__POSTGRES_URL=postgresql://... cargo test -p flora-tests contract::auth::db_ -- --ignored`
/// CI runs them in the Postgres-enabled `db-tests` job.
#[cfg(test)]
mod db_session_authority {
    use super::*;
    use ::chrono::{Duration, Utc};
    use flora_api::routes::tasks::create_tasks_router;
    use flora_core::models::{Membership, Organization, Role, Session, User};
    use flora_core::traits::UserRepository;
    use uuid::Uuid;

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
                &format!("{label}-{uniq}@example.test"),
                &format!("Session {label} User"),
            ))
            .await
            .map_err(anyhow::Error::from)
    }

    async fn seed_org(state: &AppState, label: &str) -> anyhow::Result<Organization> {
        let uniq = Uuid::now_v7().simple().to_string();
        let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
        let org = org_repo
            .create(Organization::new(
                &format!("Session {label} {uniq}"),
                &format!("session-{label}-{uniq}"),
            ))
            .await?;
        Ok(org)
    }

    async fn seed_user_org_role(state: &AppState) -> anyhow::Result<(User, Organization, Role)> {
        let user = seed_user(state, "authority").await?;
        let org = seed_org(state, "authority").await?;
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let role = role_repo.create(Role::new(org.id, "Member")).await?;
        Ok((user, org, role))
    }

    async fn seed_membership(
        state: &AppState,
        user: &User,
        org: &Organization,
        role: &Role,
    ) -> anyhow::Result<()> {
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
            .await?;
        Ok(())
    }

    async fn seed_session(
        state: &AppState,
        user_id: Uuid,
        organization_id: Uuid,
        jti: &str,
        is_active: bool,
        expires_at: ::chrono::DateTime<Utc>,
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

    fn token_for(
        config: &Config,
        user_id: Uuid,
        jti: &str,
        organization_id: Uuid,
        email: &str,
    ) -> String {
        flora_core::utils::jwt::encode_token(
            &flora_core::utils::jwt::FloraClaims::new(
                user_id,
                jti.to_string(),
                organization_id,
                email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        )
    }

    async fn protected_status(state: AppState, token: &str) -> anyhow::Result<StatusCode> {
        let router = axum::Router::new()
            .nest("/api/v1/tasks", create_tasks_router())
            .with_state(state);
        let request = http::Request::builder()
            .uri("/api/v1/tasks")
            .header("authorization", format!("Bearer {token}"))
            .body(axum::body::Body::empty())?;
        let response = ServiceExt::oneshot(router, request).await?;
        Ok(response.status())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 012)"]
    async fn db_session_valid_is_accepted() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, role) = seed_user_org_role(&state).await?;
        seed_membership(&state, &user, &org, &role).await?;
        let jti = format!("jti-valid-{}", Uuid::now_v7());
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
        assert_eq!(protected_status(state, &token).await?, StatusCode::OK);
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 012)"]
    async fn db_session_revoked_is_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, role) = seed_user_org_role(&state).await?;
        seed_membership(&state, &user, &org, &role).await?;
        let jti = format!("jti-revoked-{}", Uuid::now_v7());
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
        assert_eq!(
            protected_status(state, &token).await?,
            StatusCode::UNAUTHORIZED
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 012)"]
    async fn db_session_expired_is_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, role) = seed_user_org_role(&state).await?;
        seed_membership(&state, &user, &org, &role).await?;
        let jti = format!("jti-expired-{}", Uuid::now_v7());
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
        assert_eq!(
            protected_status(state, &token).await?,
            StatusCode::UNAUTHORIZED
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 012)"]
    async fn db_session_missing_is_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, _role) = seed_user_org_role(&state).await?;
        let jti = format!("jti-missing-{}", Uuid::now_v7());
        let token = token_for(&config, user.id, &jti, org.id, &user.email);
        assert_eq!(
            protected_status(state, &token).await?,
            StatusCode::UNAUTHORIZED
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 012)"]
    async fn db_session_user_mismatch_is_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, _role) = seed_user_org_role(&state).await?;
        let other_user = seed_user(&state, "authority-other").await?;
        let jti = format!("jti-user-mismatch-{}", Uuid::now_v7());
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
        assert_eq!(
            protected_status(state, &token).await?,
            StatusCode::UNAUTHORIZED
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 012)"]
    async fn db_session_org_mismatch_is_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, _role) = seed_user_org_role(&state).await?;
        let other_org = seed_org(&state, "authority-other").await?;
        let jti = format!("jti-org-mismatch-{}", Uuid::now_v7());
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
        assert_eq!(
            protected_status(state, &token).await?,
            StatusCode::UNAUTHORIZED
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 012)"]
    async fn db_session_nil_org_passes_auth_but_requires_org() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, _org, _role) = seed_user_org_role(&state).await?;
        let jti = format!("jti-nil-org-{}", Uuid::now_v7());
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
        assert_eq!(
            protected_status(state, &token).await?,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        Ok(())
    }

    /// C046/C2: logout revokes ONLY the session in the presented token.
    /// A stolen token must fail immediately (401), while another live session of
    /// the same user remains valid (logout != "logout everywhere").
    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 046)"]
    async fn db_logout_revokes_only_current_session() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (user, org, role) = seed_user_org_role(&state).await?;
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
            .await?;

        let jti_a = format!("jti-{}", Uuid::now_v7());
        let jti_b = format!("jti-{}", Uuid::now_v7());
        let exp = Utc::now() + ::chrono::Duration::seconds(3600);
        seed_session(&state, user.id, org.id, &jti_a, true, exp).await?;
        seed_session(&state, user.id, org.id, &jti_b, true, exp).await?;
        let token_a = token_for(&config, user.id, &jti_a, org.id, &user.email);
        let token_b = token_for(&config, user.id, &jti_b, org.id, &user.email);

        // Both tokens work before logout.
        anyhow::ensure!(
            protected_status(state.clone(), &token_a).await? != StatusCode::UNAUTHORIZED,
            "token A should be valid before logout"
        );
        anyhow::ensure!(
            protected_status(state.clone(), &token_b).await? != StatusCode::UNAUTHORIZED,
            "token B should be valid before logout"
        );

        // Logout with token A.
        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state.clone());
        let request = http::Request::builder()
            .method("POST")
            .uri("/auth/logout")
            .header("authorization", format!("Bearer {token_a}"))
            .body(axum::body::Body::empty())?;
        let response = ServiceExt::oneshot(router, request).await?;
        anyhow::ensure!(
            response.status() == StatusCode::NO_CONTENT,
            "logout should be idempotent 204: {}",
            response.status()
        );

        // A is dead (replay -> 401), B is alive (no "logout everywhere").
        anyhow::ensure!(
            protected_status(state.clone(), &token_a).await? == StatusCode::UNAUTHORIZED,
            "token A must be 401 after logout"
        );
        anyhow::ensure!(
            protected_status(state, &token_b).await? != StatusCode::UNAUTHORIZED,
            "token B must remain valid after logging out A"
        );
        Ok(())
    }
}

/// DB-backed tests for the local `POST /auth/password/login` fallback.
#[cfg(test)]
mod db_password_login {
    use super::*;
    use axum::body::{Body, to_bytes};
    use flora_core::config::bootstrap::BootstrapConfig;
    use flora_core::models::User;
    use flora_core::repositories::PgUserRepository;
    use flora_core::services::PasswordService;
    use flora_core::traits::UserRepository;
    use url::Url;
    use uuid::Uuid;

    async fn db_state() -> anyhow::Result<(AppState, Config)> {
        let url = std::env::var("FLORA_DATABASE__POSTGRES_URL")
            .ok()
            .or_else(|| std::env::var("DATABASE_URL").ok())
            .ok_or_else(|| anyhow::anyhow!("DATABASE_URL required for password login tests"))?;
        let pool = PgPool::connect(&url).await?;
        flora_core::migrations::run_migrations(&pool).await?;
        let config = Config::default();
        let state = make_test_state(pool, &config);
        Ok((state, config))
    }

    async fn seed_user(
        state: &AppState,
        email: &str,
        password: Option<&str>,
    ) -> anyhow::Result<User> {
        let repo = PgUserRepository::new((*state.db_pool).clone());
        let user = repo.create(User::new(email, "Password Test")).await?;
        if let Some(password) = password {
            let hash = PasswordService::shared().hash(password)?;
            anyhow::ensure!(
                repo.set_password_hash_if_absent(user.id, &hash, chrono::Utc::now())
                    .await?,
                "password hash should have been stored"
            );
        }
        Ok(user)
    }

    async fn grant_admin(state: &AppState, user_id: Uuid) -> anyhow::Result<()> {
        let uniq = Uuid::now_v7().simple().to_string();
        let org = PgOrganizationRepository::new((*state.db_pool).clone())
            .create(flora_core::models::Organization::new(
                &format!("Wildcard {uniq}"),
                &format!("wildcard-{uniq}"),
            ))
            .await?;
        let role = PgRoleRepository::new((*state.db_pool).clone())
            .create(flora_core::models::Role::new(org.id, "Admin"))
            .await?;
        let _membership = PgMembershipRepository::new((*state.db_pool).clone())
            .create(flora_core::models::Membership::new(
                user_id, org.id, role.id,
            ))
            .await?;
        Ok(())
    }

    async fn login(
        state: AppState,
        email: &str,
        password: &str,
    ) -> anyhow::Result<axum::response::Response> {
        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state);
        let payload = serde_json::json!({ "email": email, "password": password });
        let request = http::Request::builder()
            .method("POST")
            .uri("/auth/password/login")
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(&payload)?))?;
        Ok(ServiceExt::oneshot(router, request).await?)
    }

    async fn body(response: axum::response::Response) -> anyhow::Result<serde_json::Value> {
        let bytes = to_bytes(response.into_body(), usize::MAX).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// Fresh database: the wildcard selector resolves the oldest active user,
    /// which must not depend on accounts left by other DB contract tests.
    struct WildcardDb {
        url: String,
        name: String,
        admin: PgPool,
    }

    impl WildcardDb {
        async fn create() -> anyhow::Result<Self> {
            let base = std::env::var("FLORA_DATABASE__POSTGRES_URL")
                .ok()
                .or_else(|| std::env::var("DATABASE_URL").ok())
                .ok_or_else(|| anyhow::anyhow!("DATABASE_URL required for wildcard login tests"))?;
            let name = format!("flora_auth_wildcard_{}", Uuid::now_v7().simple());

            let mut admin_url = Url::parse(&base)?;
            admin_url.set_path("/postgres");
            let admin = PgPool::connect(admin_url.as_str()).await?;
            let _ = sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name}")))
                .execute(&admin)
                .await?;

            let mut db_url = Url::parse(&base)?;
            db_url.set_path(&format!("/{name}"));
            let url = db_url.to_string();
            let pool = PgPool::connect(&url).await?;
            flora_core::migrations::run_migrations(&pool).await?;
            Ok(Self { url, name, admin })
        }

        async fn state(&self, admin_email: Option<&str>) -> anyhow::Result<(AppState, Config)> {
            let pool = PgPool::connect(&self.url).await?;
            let config = Config {
                bootstrap: BootstrapConfig {
                    admin_email: admin_email.map(str::to_owned),
                    ..BootstrapConfig::default()
                },
                ..Config::default()
            };
            Ok((make_test_state(pool, &config), config))
        }

        async fn cleanup(self) -> anyhow::Result<()> {
            let _ = sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS {} WITH (FORCE)",
                self.name
            )))
            .execute(&self.admin)
            .await;
            Ok(())
        }
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_returns_a_fresh_session() -> anyhow::Result<()> {
        let (state, config) = db_state().await?;
        let unique = Uuid::now_v7().simple();
        let email = format!("password-{unique}@example.test");
        let user = seed_user(&state, &email, Some("senha-valida-123")).await?;

        let response = login(state.clone(), &email, "senha-valida-123").await?;
        assert_eq!(response.status(), StatusCode::OK);
        let json = body(response).await?;
        assert_eq!(json["user_id"], user.id.to_string());
        assert_eq!(json["expires_in"], config.app.session_ttl_secs);
        assert_eq!(json["next_step"], "select_or_create_organization");
        let token = json["session_token"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing session_token"))?;
        let claims = flora_core::utils::jwt::decode_token(token, &config.app.jwt_secret)?;
        assert_eq!(claims.sub, user.id.to_string());
        let session = PgSessionRepository::new((*state.db_pool).clone())
            .find_by_jti(&claims.jti)
            .await?
            .ok_or_else(|| anyhow::anyhow!("session not stored"))?;
        assert!(session.is_active);
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_returns_the_same_401_for_wrong_password_and_unknown_user()
    -> anyhow::Result<()> {
        let (state, _config) = db_state().await?;
        let unique = Uuid::now_v7().simple();
        let email = format!("password-fail-{unique}@example.test");
        let _user = seed_user(&state, &email, Some("senha-valida-123")).await?;

        let wrong = login(state.clone(), &email, "senha-errada-123").await?;
        let unknown = login(
            state,
            &format!("desconhecido-{unique}@example.test"),
            "senha-errada-123",
        )
        .await?;
        assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(unknown.status(), StatusCode::UNAUTHORIZED);
        let wrong_body = body(wrong).await?;
        let unknown_body = body(unknown).await?;
        assert_eq!(wrong_body, unknown_body);
        assert_eq!(wrong_body["error"], "invalid_credentials");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_rejects_users_without_a_password() -> anyhow::Result<()> {
        let (state, _config) = db_state().await?;
        let unique = Uuid::now_v7().simple();
        let email = format!("oidc-only-{unique}@example.test");
        let _user = seed_user(&state, &email, None).await?;

        let response = login(state, &email, "senha-errada-123").await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(body(response).await?["error"], "invalid_credentials");
        Ok(())
    }
    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_rejects_inactive_account() -> anyhow::Result<()> {
        let (state, _config) = db_state().await?;
        let unique = Uuid::now_v7().simple();
        let email = format!("password-inactive-{unique}@example.test");
        let user = seed_user(&state, &email, Some("SenhaValida@12345")).await?;
        PgUserRepository::new((*state.db_pool).clone())
            .deactivate(user.id)
            .await?;

        let response = login(state, &email, "SenhaValida@12345").await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(body(response).await?["error"], "invalid_credentials");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_wildcard_expired_returns_401() -> anyhow::Result<()> {
        let db = WildcardDb::create().await?;
        let (state, config) = db.state(Some("*")).await?;
        let unique = Uuid::now_v7().simple();

        let inactive = seed_user(
            &state,
            &format!("wildcard-inactive-{unique}@example.test"),
            Some("SenhaInativa@12345"),
        )
        .await?;
        PgUserRepository::new((*state.db_pool).clone())
            .deactivate(inactive.id)
            .await?;
        let first = seed_user(
            &state,
            &format!("wildcard-first-{unique}@example.test"),
            Some("SenhaPrimeira@12345"),
        )
        .await?;
        grant_admin(&state, first.id).await?;
        let second = seed_user(
            &state,
            &format!("wildcard-second-{unique}@example.test"),
            Some("SenhaSegunda@12345"),
        )
        .await?;

        // ADR-0007 expired on 2026-11-29: even with the opt-in present, `*`
        // no longer resolves to an administrator and returns the same 401 as
        // an unknown user. Exact-email login is covered by
        // db_password_login_exact_email_is_preserved_under_wildcard_opt_in.
        let _ = (&first, &second, &config);
        let response = login(state.clone(), "  *  ", "SenhaPrimeira@12345").await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let json = body(response).await?;
        assert_eq!(json["error"], "invalid_credentials");
        assert!(json.get("session_token").is_none());

        db.cleanup().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_wildcard_without_opt_in_returns_401() -> anyhow::Result<()> {
        let db = WildcardDb::create().await?;
        let unique = Uuid::now_v7().simple();
        let (seed_state, _) = db.state(None).await?;
        let _user = seed_user(
            &seed_state,
            &format!("wildcard-gated-{unique}@example.test"),
            Some("SenhaValida@12345"),
        )
        .await?;

        // Absent opt-in and an opt-in for a concrete address both reject `*`.
        for admin_email in [None, Some("admin@example.test")] {
            let (state, _) = db.state(admin_email).await?;
            let wildcard = login(state, "*", "SenhaValida@12345").await?;
            assert_eq!(wildcard.status(), StatusCode::UNAUTHORIZED);
            let wildcard_body = body(wildcard).await?;
            assert_eq!(wildcard_body["error"], "invalid_credentials");
            assert!(wildcard_body.get("session_token").is_none());
            assert!(
                !serde_json::to_string(&wildcard_body)?.contains("SenhaValida@12345"),
                "401 body must not echo the submitted password"
            );
        }

        db.cleanup().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_exact_email_is_preserved_under_wildcard_opt_in() -> anyhow::Result<()>
    {
        let db = WildcardDb::create().await?;
        let (state, config) = db.state(Some("*")).await?;
        let unique = Uuid::now_v7().simple();
        let first = seed_user(
            &state,
            &format!("wildcard-exact-first-{unique}@example.test"),
            Some("SenhaPrimeira@12345"),
        )
        .await?;
        let second = seed_user(
            &state,
            &format!("wildcard-exact-second-{unique}@example.test"),
            Some("SenhaSegunda@12345"),
        )
        .await?;

        let response = login(
            state,
            &format!("  {}  ", second.email.to_uppercase()),
            "SenhaSegunda@12345",
        )
        .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let json = body(response).await?;
        assert_eq!(json["user_id"], second.id.to_string());
        assert_ne!(json["user_id"], first.id.to_string());
        let token = json["session_token"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing session_token"))?;
        let claims = flora_core::utils::jwt::decode_token(token, &config.app.jwt_secret)?;
        assert_eq!(claims.sub, second.id.to_string());

        db.cleanup().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_only_exact_wildcard_token_is_accepted() -> anyhow::Result<()> {
        let db = WildcardDb::create().await?;
        let (state, _) = db.state(Some("*")).await?;
        let unique = Uuid::now_v7().simple();
        let _user = seed_user(
            &state,
            &format!("wildcard-token-{unique}@example.test"),
            Some("SenhaValida@12345"),
        )
        .await?;

        let unknown = login(
            state.clone(),
            &format!("desconhecido-{unique}@example.test"),
            "SenhaValida@12345",
        )
        .await?;
        assert_eq!(unknown.status(), StatusCode::UNAUTHORIZED);
        let unknown_body = body(unknown).await?;

        for selector in ["*@x.com", "foo*", "**", "* *", "*admin@example.test"] {
            let response = login(state.clone(), selector, "SenhaValida@12345").await?;
            assert_eq!(
                response.status(),
                StatusCode::UNAUTHORIZED,
                "{selector} must not activate the wildcard selector"
            );
            assert_eq!(
                body(response).await?,
                unknown_body,
                "{selector} must not activate the wildcard selector"
            );
        }

        db.cleanup().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_wildcard_wrong_password_matches_unknown_user_401()
    -> anyhow::Result<()> {
        let db = WildcardDb::create().await?;
        let (state, _) = db.state(Some("*")).await?;
        let unique = Uuid::now_v7().simple();
        let _user = seed_user(
            &state,
            &format!("wildcard-wrong-{unique}@example.test"),
            Some("SenhaCorreta@12345"),
        )
        .await?;

        let wrong = login(state.clone(), "*", "SenhaErrada@12345").await?;
        let unknown = login(
            state,
            &format!("desconhecido-{unique}@example.test"),
            "SenhaErrada@12345",
        )
        .await?;
        assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(unknown.status(), StatusCode::UNAUTHORIZED);
        let wrong_body = body(wrong).await?;
        assert_eq!(wrong_body, body(unknown).await?);
        assert_eq!(wrong_body["error"], "invalid_credentials");
        assert!(
            !serde_json::to_string(&wrong_body)?.contains("SenhaErrada@12345"),
            "401 body must not echo the submitted password"
        );

        db.cleanup().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_login_wildcard_without_active_user_returns_401() -> anyhow::Result<()> {
        let db = WildcardDb::create().await?;
        let (state, _) = db.state(Some("*")).await?;
        let unique = Uuid::now_v7().simple();
        let user = seed_user(
            &state,
            &format!("wildcard-inactive-{unique}@example.test"),
            Some("SenhaValida@12345"),
        )
        .await?;
        PgUserRepository::new((*state.db_pool).clone())
            .deactivate(user.id)
            .await?;

        let response = login(state, "*", "SenhaValida@12345").await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(body(response).await?["error"], "invalid_credentials");

        db.cleanup().await?;
        Ok(())
    }
}

/// DB-backed OIDC callback contract tests exercising a local mock HTTP `IdP` (cycle 118).
#[cfg(test)]
mod db_oidc_callback {
    use super::*;
    use crate::oidc_mock::{MockAuthorizationGrant, MockOidcIdpServer};
    use flora_core::repositories::{
        PgMembershipRepository, PgOrganizationRepository, PgRoleRepository, PgSessionRepository,
        PgUserRepository,
    };
    use flora_core::traits::{
        MembershipRepository, OrganizationRepository, RoleRepository, SessionRepository,
        UserRepository,
    };
    use flora_core::utils::pkce::derive_s256_challenge;
    use std::collections::HashMap;
    use uuid::Uuid;

    async fn connect_oidc_router(
        idp: &MockOidcIdpServer,
        client_secret: &str,
        idp_org_claim: Option<&str>,
    ) -> anyhow::Result<(PgPool, Config, axum::Router)> {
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

        let mut config = Config::default();
        idp.issuer_url().clone_into(&mut config.oidc.issuer_url);
        "flora@localhost".clone_into(&mut config.oidc.client_id);
        client_secret.clone_into(&mut config.oidc.client_secret);
        config.oidc.idp_org_claim = idp_org_claim.map(str::to_owned);

        let state = make_test_state(pool.clone(), &config);
        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state);
        Ok((pool, config, router))
    }

    async fn perform_mock_oidc_login_with_claims(
        router: &axum::Router,
        idp: &MockOidcIdpServer,
        sub: &str,
        email: &str,
        name: Option<&str>,
        extra_claims: serde_json::Map<String, serde_json::Value>,
    ) -> anyhow::Result<(axum::response::Response, String, String)> {
        let login_resp = ServiceExt::oneshot(
            router.clone(),
            http::Request::builder()
                .uri("/auth/login")
                .body(axum::body::Body::empty())?,
        )
        .await?;
        assert_eq!(login_resp.status(), StatusCode::OK);
        // G6: replay the browser-bound state cookie on the callback.
        let state_cookie = login_resp
            .headers()
            .get(http::header::SET_COOKIE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .ok_or_else(|| anyhow::anyhow!("login must set the OIDC state cookie"))?
            .to_owned();
        let login_bytes = axum::body::to_bytes(login_resp.into_body(), usize::MAX).await?;
        let login_json: serde_json::Value = serde_json::from_slice(&login_bytes)?;

        let oauth_state = login_json["state"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing state"))?
            .to_owned();
        let auth_url = login_json["authorization_url"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing authorization_url"))?;
        let parsed = url::Url::parse(auth_url)?;
        let pairs: HashMap<String, String> = parsed.query_pairs().into_owned().collect();
        let redirect_uri = pairs
            .get("redirect_uri")
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("missing redirect_uri"))?;
        let code_challenge = pairs
            .get("code_challenge")
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("missing code_challenge"))?;
        let nonce = pairs
            .get("nonce")
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("missing nonce"))?;

        let code = format!("code-{}", Uuid::now_v7());
        let mut grant = MockAuthorizationGrant::new(
            sub,
            Some(email.to_owned()),
            name.map(str::to_owned),
            redirect_uri,
            code_challenge.clone(),
            nonce,
        );
        grant.extra_claims = extra_claims;
        idp.register_code(code.clone(), grant).await;

        let callback_resp = ServiceExt::oneshot(
            router.clone(),
            http::Request::builder()
                .uri(format!("/auth/callback?code={code}&state={oauth_state}"))
                .header("cookie", state_cookie)
                .body(axum::body::Body::empty())?,
        )
        .await?;

        Ok((callback_resp, code, code_challenge))
    }

    async fn perform_mock_oidc_login(
        router: &axum::Router,
        idp: &MockOidcIdpServer,
        sub: &str,
        email: &str,
        name: Option<&str>,
    ) -> anyhow::Result<(axum::response::Response, String, String)> {
        perform_mock_oidc_login_with_claims(router, idp, sub, email, name, serde_json::Map::new())
            .await
    }

    async fn callback_login_json(
        router: &axum::Router,
        idp: &MockOidcIdpServer,
        sub: &str,
        email: &str,
        extra_claims: serde_json::Map<String, serde_json::Value>,
    ) -> anyhow::Result<(serde_json::Value, String)> {
        let (resp, _code, _challenge) = perform_mock_oidc_login_with_claims(
            router,
            idp,
            sub,
            email,
            Some("Mapped Member"),
            extra_claims,
        )
        .await?;
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
        let json: serde_json::Value = serde_json::from_slice(&bytes)?;
        let jwt = json["session_token"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing session_token"))?
            .to_owned();
        Ok((json, jwt))
    }

    async fn seed_mapped_org(
        pool: &PgPool,
        idp_org_id: &str,
    ) -> anyhow::Result<flora_core::models::Organization> {
        let unique = Uuid::now_v7().simple();
        let org = flora_core::models::Organization::new("Mapped Org", &format!("mapped-{unique}"))
            .with_idp_org_id(idp_org_id);
        let created = PgOrganizationRepository::new(pool.clone())
            .create(org)
            .await?;
        Ok(created)
    }

    async fn seed_mapped_member(
        pool: &PgPool,
        org: &flora_core::models::Organization,
        sub: &str,
        email: &str,
    ) -> anyhow::Result<flora_core::models::User> {
        let role = PgRoleRepository::new(pool.clone())
            .create(flora_core::models::Role::new(org.id, "Member"))
            .await?;
        let mut user = flora_core::models::User::new(email, "Mapped Member");
        user.oidc_subject = Some(sub.to_owned());
        let user = PgUserRepository::new(pool.clone()).create(user).await?;
        let _membership = PgMembershipRepository::new(pool.clone())
            .create(flora_core::models::Membership::new(
                user.id, org.id, role.id,
            ))
            .await?;
        Ok(user)
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 118)"]
    async fn db_oidc_callback_exchanges_code_registers_new_user_and_creates_session()
    -> anyhow::Result<()> {
        let client_secret = "oidc-db-contract-secret";
        let idp = MockOidcIdpServer::start("flora@localhost", client_secret).await?;
        let (pool, config, router) = connect_oidc_router(&idp, client_secret, None).await?;

        let unique = Uuid::now_v7().simple();
        let sub = format!("oidc-sub-{unique}");
        let raw_email = format!("  OidcNew-{unique}@Example.Test ");
        let expected_email = format!("oidcnew-{unique}@example.test");

        let (resp, code, code_challenge) =
            perform_mock_oidc_login(&router, &idp, &sub, &raw_email, Some("OIDC Contract User"))
                .await?;
        assert_eq!(resp.status(), StatusCode::OK);

        let token_requests = idp.take_token_requests().await;
        assert_eq!(token_requests.len(), 1);
        assert_eq!(token_requests[0].code.as_deref(), Some(code.as_str()));
        let verifier = token_requests[0]
            .code_verifier
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("missing PKCE code_verifier"))?;
        assert_eq!(derive_s256_challenge(verifier), code_challenge);

        let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
        let json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
        assert_eq!(json["next_step"], "select_or_create_organization");
        let jwt = json["session_token"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing session_token"))?;
        let user_id_str = json["user_id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing user_id"))?;

        let claims = flora_core::utils::jwt::decode_token(jwt, &config.app.jwt_secret)?;
        assert_eq!(claims.sub, user_id_str);
        assert_eq!(claims.email, expected_email);
        assert!(claims.org_id().is_nil());

        let user_repo = PgUserRepository::new(pool.clone());
        let user = user_repo
            .find_by_oidc_subject(&sub)
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected registered OIDC user in PostgreSQL"))?;
        assert_eq!(user.id.to_string(), user_id_str);
        assert_eq!(user.email, expected_email);
        assert_eq!(user.oidc_subject.as_deref(), Some(sub.as_str()));
        assert_eq!(user.display_name, "OIDC Contract User");

        let session_repo = PgSessionRepository::new(pool);
        let session = session_repo
            .find_by_jti(&claims.jti)
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected persisted OIDC session in PostgreSQL"))?;
        assert!(session.is_active);
        assert_eq!(session.user_id, user.id);
        assert!(session.organization_id.is_nil());

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 118)"]
    async fn db_oidc_callback_existing_user_login_and_rejects_deactivated_or_conflicting_subject()
    -> anyhow::Result<()> {
        let client_secret = "oidc-db-security-secret";
        let idp = MockOidcIdpServer::start("flora@localhost", client_secret).await?;
        let (pool, config, router) = connect_oidc_router(&idp, client_secret, None).await?;

        let unique = Uuid::now_v7().simple();
        let sub = format!("oidc-primary-{unique}");
        let email = format!("oidc-existing-{unique}@example.test");

        // 1. Initial registration login.
        let (first_resp, _, _) =
            perform_mock_oidc_login(&router, &idp, &sub, &email, Some("Primary User")).await?;
        assert_eq!(first_resp.status(), StatusCode::OK);
        let first_json: serde_json::Value = serde_json::from_slice(
            &axum::body::to_bytes(first_resp.into_body(), usize::MAX).await?,
        )?;
        let first_user_id = first_json["user_id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing user_id on first login"))?
            .to_owned();
        let first_claims = flora_core::utils::jwt::decode_token(
            first_json["session_token"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("missing session_token"))?,
            &config.app.jwt_secret,
        )?;

        // 2. Subsequent login with same oidc_subject reuses existing user and issues new jti.
        let (second_resp, _, _) =
            perform_mock_oidc_login(&router, &idp, &sub, &email, Some("Primary User")).await?;
        assert_eq!(second_resp.status(), StatusCode::OK);
        let second_json: serde_json::Value = serde_json::from_slice(
            &axum::body::to_bytes(second_resp.into_body(), usize::MAX).await?,
        )?;
        assert_eq!(
            second_json["user_id"].as_str(),
            Some(first_user_id.as_str())
        );
        let second_claims = flora_core::utils::jwt::decode_token(
            second_json["session_token"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("missing second session_token"))?,
            &config.app.jwt_secret,
        )?;
        assert_ne!(first_claims.jti, second_claims.jti);

        // 3. Conflicting oidc_subject claiming the same email must be rejected with 401 Unauthorized.
        let conflicting_sub = format!("oidc-attacker-{unique}");
        let (conflict_resp, _, _) =
            perform_mock_oidc_login(&router, &idp, &conflicting_sub, &email, Some("Attacker"))
                .await?;
        assert_eq!(conflict_resp.status(), StatusCode::UNAUTHORIZED);

        // 4. Deactivated user must be rejected with 401 Unauthorized on OIDC callback.
        let user_uuid = Uuid::parse_str(&first_user_id)?;
        let user_repo = PgUserRepository::new(pool);
        user_repo.deactivate(user_uuid).await?;
        let (deactivated_resp, _, _) =
            perform_mock_oidc_login(&router, &idp, &sub, &email, Some("Primary User")).await?;
        assert_eq!(deactivated_resp.status(), StatusCode::UNAUTHORIZED);

        // 5. Pre-existing local user without oidc_subject (`NULL`, e.g. Seed bootstrap admin)
        // binds `oidc_subject` atomically on first verified OIDC login and rejects subsequent
        // conflicting subjects claiming the same email.
        let unlinked_email = format!("local-unlinked-{unique}@example.test");
        let unlinked_user = flora_core::models::User::new(&unlinked_email, "Local Unlinked");
        let unlinked_created = user_repo.create(unlinked_user).await?;
        assert!(unlinked_created.oidc_subject.is_none());

        let first_bind_sub = format!("oidc-bind-{unique}");
        let (bind_resp, _, _) = perform_mock_oidc_login(
            &router,
            &idp,
            &first_bind_sub,
            &unlinked_email,
            Some("Local Unlinked"),
        )
        .await?;
        assert_eq!(bind_resp.status(), StatusCode::OK);
        let bound_user = user_repo
            .find_by_id(unlinked_created.id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected bound local user in PostgreSQL"))?;
        assert_eq!(
            bound_user.oidc_subject.as_deref(),
            Some(first_bind_sub.as_str())
        );

        let hijack_sub = format!("oidc-hijack-{unique}");
        let (hijack_resp, _, _) = perform_mock_oidc_login(
            &router,
            &idp,
            &hijack_sub,
            &unlinked_email,
            Some("Hijacker"),
        )
        .await?;
        assert_eq!(hijack_resp.status(), StatusCode::UNAUTHORIZED);

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (spec 209)"]
    async fn db_oidc_callback_mapped_member_resolves_tenant_session() -> anyhow::Result<()> {
        let client_secret = "oidc-idp-tenant-secret";
        let idp = MockOidcIdpServer::start("flora@localhost", client_secret).await?;
        let (pool, config, router) =
            connect_oidc_router(&idp, client_secret, Some("flora_org")).await?;
        let unique = Uuid::now_v7().simple();
        let idp_org = format!("zitadel-org-{unique}");
        let org = seed_mapped_org(&pool, &idp_org).await?;
        let sub = format!("oidc-sub-{unique}");
        let email = format!("mapped-{unique}@example.test");
        let _member = seed_mapped_member(&pool, &org, &sub, &email).await?;

        let mut extra = serde_json::Map::new();
        let _previous = extra.insert(
            "flora_org".to_owned(),
            serde_json::Value::String(idp_org.clone()),
        );
        let (json, jwt) = callback_login_json(&router, &idp, &sub, &email, extra).await?;

        assert_eq!(
            json["organization_id"].as_str(),
            Some(org.id.to_string().as_str())
        );
        assert_eq!(json["next_step"], "authenticated");
        let claims = flora_core::utils::jwt::decode_token(&jwt, &config.app.jwt_secret)?;
        assert_eq!(claims.org_id(), org.id);
        let session = PgSessionRepository::new(pool)
            .find_by_jti(&claims.jti)
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected persisted session"))?;
        assert_eq!(session.organization_id, org.id);
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (spec 209)"]
    async fn db_oidc_callback_mapped_nonmember_falls_back_to_preselection() -> anyhow::Result<()> {
        let client_secret = "oidc-idp-nonmember-secret";
        let idp = MockOidcIdpServer::start("flora@localhost", client_secret).await?;
        let (pool, config, router) =
            connect_oidc_router(&idp, client_secret, Some("flora_org")).await?;
        let unique = Uuid::now_v7().simple();
        let idp_org = format!("zitadel-org-{unique}");
        let _mapped_org = seed_mapped_org(&pool, &idp_org).await?;
        let sub = format!("oidc-sub-{unique}");
        let email = format!("nonmember-{unique}@example.test");

        let mut extra = serde_json::Map::new();
        let _previous = extra.insert(
            "flora_org".to_owned(),
            serde_json::Value::String(idp_org.clone()),
        );
        let (json, jwt) = callback_login_json(&router, &idp, &sub, &email, extra).await?;

        assert!(json.get("organization_id").is_none());
        assert_eq!(json["next_step"], "select_or_create_organization");
        let claims = flora_core::utils::jwt::decode_token(&jwt, &config.app.jwt_secret)?;
        assert!(claims.org_id().is_nil());
        let session = PgSessionRepository::new(pool)
            .find_by_jti(&claims.jti)
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected persisted session"))?;
        assert!(session.organization_id.is_nil());
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (spec 209)"]
    async fn db_oidc_callback_configured_claim_absent_falls_back_to_preselection()
    -> anyhow::Result<()> {
        let client_secret = "oidc-idp-absent-secret";
        let idp = MockOidcIdpServer::start("flora@localhost", client_secret).await?;
        let (pool, config, router) =
            connect_oidc_router(&idp, client_secret, Some("flora_org")).await?;
        let unique = Uuid::now_v7().simple();
        let idp_org = format!("zitadel-org-{unique}");
        let org = seed_mapped_org(&pool, &idp_org).await?;
        let sub = format!("oidc-sub-{unique}");
        let email = format!("absent-{unique}@example.test");
        let _member = seed_mapped_member(&pool, &org, &sub, &email).await?;

        // Claim configured and membership exists, but the token carries no
        // organization claim: the pre-selection fallback must stay identical.
        let (json, jwt) =
            callback_login_json(&router, &idp, &sub, &email, serde_json::Map::new()).await?;

        assert!(json.get("organization_id").is_none());
        assert_eq!(json["next_step"], "select_or_create_organization");
        let claims = flora_core::utils::jwt::decode_token(&jwt, &config.app.jwt_secret)?;
        assert!(claims.org_id().is_nil());
        let session = PgSessionRepository::new(pool.clone())
            .find_by_jti(&claims.jti)
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected persisted session"))?;
        assert!(session.organization_id.is_nil());

        // Phase 2: claim present in the token but pointing at an organization
        // with no Flora mapping — the same indistinguishable nil fallback.
        let unmapped_sub = format!("oidc-sub-unmapped-{unique}");
        let unmapped_email = format!("unmapped-{unique}@example.test");
        let mut unmapped_extra = serde_json::Map::new();
        let _previous = unmapped_extra.insert(
            "flora_org".to_owned(),
            serde_json::Value::String(format!("no-such-org-{unique}")),
        );
        let (json, jwt) = callback_login_json(
            &router,
            &idp,
            &unmapped_sub,
            &unmapped_email,
            unmapped_extra,
        )
        .await?;
        assert!(json.get("organization_id").is_none());
        assert_eq!(json["next_step"], "select_or_create_organization");
        let claims = flora_core::utils::jwt::decode_token(&jwt, &config.app.jwt_secret)?;
        assert!(claims.org_id().is_nil());
        let session = PgSessionRepository::new(pool)
            .find_by_jti(&claims.jti)
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected persisted session"))?;
        assert!(session.organization_id.is_nil());
        Ok(())
    }
}

/// DB-backed tests for the OIDC session lifecycle (166): refresh rotation,
/// RP-initiated logout and UNIQUE `oidc_subject`.
#[cfg(test)]
mod db_oidc_lifecycle {
    use super::*;
    use ::chrono::{Duration, Utc};
    use flora_core::models::{Membership, Organization, Role, Session, User};
    use flora_core::repositories::{
        PgMembershipRepository, PgOrganizationRepository, PgRoleRepository, PgSessionRepository,
        PgUserRepository,
    };
    use flora_core::traits::{MembershipRepository, SessionRepository, UserRepository};
    use uuid::Uuid;

    async fn db_state(config: Config) -> anyhow::Result<Option<(AppState, Config)>> {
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
        let state = make_test_state(pool, &config);
        Ok(Some((state, config)))
    }

    async fn seed_user_org(state: &AppState) -> anyhow::Result<(User, Uuid)> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let user = user_repo
            .create(User::new(
                &format!("lifecycle-{uniq}@example.test"),
                "Lifecycle User",
            ))
            .await?;
        let org = org_repo
            .create(Organization::new(
                &format!("Lifecycle {uniq}"),
                &format!("lifecycle-{uniq}"),
            ))
            .await?;
        let role = role_repo.create(Role::new(org.id, "Member")).await?;
        let _ = PgMembershipRepository::new((*state.db_pool).clone())
            .create(Membership::new(user.id, org.id, role.id))
            .await?;
        Ok((user, org.id))
    }

    async fn seed_session(
        state: &AppState,
        user_id: Uuid,
        organization_id: Uuid,
        jti: &str,
        id_token_hint: Option<&str>,
    ) -> anyhow::Result<()> {
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let now = Utc::now();
        let _ = session_repo
            .create(Session {
                id: Uuid::now_v7(),
                user_id,
                organization_id,
                jti: jti.to_owned(),
                refresh_token_id: None,
                id_token_hint: id_token_hint.map(str::to_owned),
                client_ip: None,
                user_agent: None,
                expires_at: now + Duration::seconds(3600),
                last_activity_at: now,
                is_active: true,
                created_at: now,
                updated_at: now,
            })
            .await?;
        Ok(())
    }

    fn token_for(config: &Config, user: &User, jti: &str, organization_id: Uuid) -> String {
        flora_core::utils::jwt::encode_token(
            &flora_core::utils::jwt::FloraClaims::new(
                user.id,
                jti.to_owned(),
                organization_id,
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        )
    }

    async fn post_json(
        router: axum::Router,
        uri: &str,
        body: String,
        bearer: Option<&str>,
    ) -> anyhow::Result<axum::response::Response> {
        let mut builder = http::Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json");
        if let Some(token) = bearer {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        Ok(ServiceExt::oneshot(router, builder.body(axum::body::Body::from(body))?).await?)
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_refresh_rotates_jti_and_revokes_previous() -> anyhow::Result<()> {
        let Some((state, config)) = db_state(Config::default()).await? else {
            return Ok(());
        };
        let (user, org_id) = seed_user_org(&state).await?;
        let old_jti = format!("jti-refresh-{}", Uuid::now_v7());
        seed_session(&state, user.id, org_id, &old_jti, None).await?;
        let token = token_for(&config, &user, &old_jti, org_id);

        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state.clone());
        let body = serde_json::json!({ "session_token": token }).to_string();
        let response = post_json(router.clone(), "/auth/refresh", body.clone(), None).await?;
        anyhow::ensure!(
            response.status() == StatusCode::OK,
            "refresh should succeed: {}",
            response.status()
        );
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
        let json: serde_json::Value = serde_json::from_slice(&bytes)?;
        let new_token = json["session_token"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing session_token"))?;
        let claims = flora_core::utils::jwt::decode_token(new_token, &config.app.jwt_secret)?;
        anyhow::ensure!(claims.jti != old_jti, "refresh must rotate the jti");

        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let old = session_repo.find_by_jti(&old_jti).await?;
        anyhow::ensure!(
            old.is_some_and(|session| !session.is_active),
            "the previous session must be revoked"
        );
        let new = session_repo.find_by_jti(&claims.jti).await?;
        anyhow::ensure!(
            new.is_some_and(|session| session.is_active
                && session.refresh_token_id.as_deref() == Some(old_jti.as_str())),
            "the rotated session must chain the previous jti"
        );

        // Replaying the previous token fails because its session is inactive.
        let replay = post_json(router, "/auth/refresh", body, None).await?;
        anyhow::ensure!(
            replay.status() == StatusCode::UNAUTHORIZED,
            "replay must be 401: {}",
            replay.status()
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_refresh_after_membership_removal_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state(Config::default()).await? else {
            return Ok(());
        };
        let (user, org_id) = seed_user_org(&state).await?;
        let jti = format!("jti-refresh-removed-{}", Uuid::now_v7());
        seed_session(&state, user.id, org_id, &jti, None).await?;
        let token = token_for(&config, &user, &jti, org_id);

        PgMembershipRepository::new((*state.db_pool).clone())
            .delete(user.id, org_id)
            .await?;

        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state);
        let body = serde_json::json!({ "session_token": token }).to_string();
        let response = post_json(router, "/auth/refresh", body, None).await?;
        anyhow::ensure!(
            response.status() == StatusCode::UNAUTHORIZED,
            "refresh after membership removal must be 401: {}",
            response.status()
        );
        Ok(())
    }

    async fn password_login_json(
        router: axum::Router,
        email: &str,
        password: &str,
    ) -> anyhow::Result<(StatusCode, serde_json::Value)> {
        let body = serde_json::json!({ "email": email, "password": password }).to_string();
        let resp = post_json(router, "/auth/password/login", body, None).await?;
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
        let json: serde_json::Value = serde_json::from_slice(&bytes)?;
        Ok((status, json))
    }

    async fn assert_replace_password_hash_cas(
        user_repo: &PgUserRepository,
        uniq: &str,
        initial_password: &str,
    ) -> anyhow::Result<()> {
        // CAS no repositório: hash esperado velho não grava nada; o certo grava e limpa o flag.
        let cas_email = format!("revoke-cas-{uniq}@example.test");
        let cas_hash1 = flora_core::services::PasswordService::shared().hash(initial_password)?;
        let mut cas_user = User::new(&cas_email, "Cas User");
        cas_user.password_hash = Some(cas_hash1.clone());
        cas_user.must_change_password = true;
        let cas_created = user_repo.create(cas_user).await?;
        let cas_hash2 =
            flora_core::services::PasswordService::shared().hash("SenhaNova@12345678")?;
        let stale_swap = user_repo
            .replace_password_hash(cas_created.id, "stale-hash-value", &cas_hash2, Utc::now())
            .await?;
        anyhow::ensure!(!stale_swap, "CAS with stale expected hash must not update");
        let after_stale = user_repo
            .find_by_id(cas_created.id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("cas user vanished"))?;
        anyhow::ensure!(
            after_stale.password_hash.as_deref() == Some(cas_hash1.as_str())
                && after_stale.must_change_password,
            "stale CAS must leave hash and flag untouched"
        );
        let swapped = user_repo
            .replace_password_hash(cas_created.id, &cas_hash1, &cas_hash2, Utc::now())
            .await?;
        anyhow::ensure!(swapped, "CAS with the stored hash must update");
        let after_swap = user_repo
            .find_by_id(cas_created.id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("cas user vanished"))?;
        anyhow::ensure!(
            after_swap.password_hash.as_deref() == Some(cas_hash2.as_str())
                && !after_swap.must_change_password,
            "successful CAS must store the new hash and clear the flag"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_change_revokes_other_sessions() -> anyhow::Result<()> {
        let Some((state, _config)) = db_state(Config::default()).await? else {
            return Ok(());
        };
        let uniq = Uuid::now_v7().simple().to_string();
        let email = format!("revoke-{uniq}@example.test");
        let initial_password = "SenhaInicial@123456";
        let mut provisioned = User::new(&email, "Revoke Sessions");
        provisioned.password_hash =
            Some(flora_core::services::PasswordService::shared().hash(initial_password)?);
        provisioned.password_updated_at = Some(Utc::now());
        provisioned.must_change_password = true;
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let user = user_repo.create(provisioned).await?;

        assert_replace_password_hash_cas(&user_repo, &uniq, initial_password).await?;

        // Duas sessões vivas do mesmo usuário; a troca acontece pela sessão B.
        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state.clone());
        let (status_a, login_a) =
            password_login_json(router.clone(), &email, initial_password).await?;
        let (status_b, login_b) =
            password_login_json(router.clone(), &email, initial_password).await?;
        anyhow::ensure!(
            status_a == StatusCode::OK && status_b == StatusCode::OK,
            "both logins must succeed"
        );
        let token_a = login_a["session_token"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let token_b = login_b["session_token"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        anyhow::ensure!(
            !token_a.is_empty() && token_a != token_b,
            "the two logins must mint distinct sessions"
        );

        let changed = post_json(
            router.clone(),
            "/auth/change-password",
            serde_json::json!({
                "current_password": initial_password,
                "new_password": "SenhaNova@12345678"
            })
            .to_string(),
            Some(&token_b),
        )
        .await?;
        anyhow::ensure!(
            changed.status() == StatusCode::OK,
            "change-password via session B must succeed: {}",
            changed.status()
        );
        let bytes = axum::body::to_bytes(changed.into_body(), usize::MAX).await?;
        let changed_json: serde_json::Value = serde_json::from_slice(&bytes)?;
        anyhow::ensure!(
            changed_json["revoked_sessions"] == 1,
            "response must report the revoked session count: {changed_json}"
        );

        // Direct count (spec 220 removed the pool-direct find_active_by_user_id):
        // exactly one active session must survive the rotation.
        let active_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sessions \
             WHERE user_id = $1 AND is_active = true AND expires_at > NOW()",
        )
        .bind(user.id)
        .fetch_one(&*state.db_pool)
        .await?;
        anyhow::ensure!(
            active_count == 1,
            "exactly one active session must survive rotation, got {active_count}"
        );

        let refresh_a = post_json(
            router.clone(),
            "/auth/refresh",
            serde_json::json!({ "session_token": token_a }).to_string(),
            None,
        )
        .await?;
        anyhow::ensure!(
            refresh_a.status() == StatusCode::UNAUTHORIZED,
            "revoked session A must not refresh: {}",
            refresh_a.status()
        );
        let refresh_b = post_json(
            router,
            "/auth/refresh",
            serde_json::json!({ "session_token": token_b }).to_string(),
            None,
        )
        .await?;
        anyhow::ensure!(
            refresh_b.status() == StatusCode::OK,
            "rotating session B must still refresh: {}",
            refresh_b.status()
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_password_change_clears_must_change_flag() -> anyhow::Result<()> {
        let Some((state, _config)) = db_state(Config::default()).await? else {
            return Ok(());
        };
        // Provisioned-style user: admin-known initial password + forced rotation.
        let uniq = Uuid::now_v7().simple().to_string();
        let email = format!("mustchange-{uniq}@example.test");
        let initial_password = "SenhaInicial@123456";
        let mut provisioned = User::new(&email, "Must Change");
        provisioned.password_hash =
            Some(flora_core::services::PasswordService::shared().hash(initial_password)?);
        provisioned.password_updated_at = Some(Utc::now());
        provisioned.must_change_password = true;
        let user = PgUserRepository::new((*state.db_pool).clone())
            .create(provisioned)
            .await?;
        anyhow::ensure!(user.must_change_password, "seed must carry the flag");

        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state.clone());
        let (login_status, login_json) =
            password_login_json(router.clone(), &email, initial_password).await?;
        anyhow::ensure!(
            login_status == StatusCode::OK,
            "password login must succeed: {login_status}"
        );
        anyhow::ensure!(
            login_json["must_change_password"] == true,
            "login must signal must_change_password: {login_json}"
        );
        let token = login_json["session_token"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing session_token"))?
            .to_owned();

        let wrong = post_json(
            router.clone(),
            "/auth/change-password",
            serde_json::json!({
                "current_password": "SenhaErrada@123456",
                "new_password": "SenhaNova@12345678"
            })
            .to_string(),
            Some(&token),
        )
        .await?;
        anyhow::ensure!(
            wrong.status() == StatusCode::UNAUTHORIZED,
            "wrong current password must be 401: {}",
            wrong.status()
        );

        let weak = post_json(
            router.clone(),
            "/auth/change-password",
            serde_json::json!({ "current_password": initial_password, "new_password": "curta" })
                .to_string(),
            Some(&token),
        )
        .await?;
        anyhow::ensure!(
            weak.status() == StatusCode::UNPROCESSABLE_ENTITY,
            "weak new password must be 422: {}",
            weak.status()
        );

        let changed = post_json(
            router.clone(),
            "/auth/change-password",
            serde_json::json!({
                "current_password": initial_password,
                "new_password": "SenhaNova@12345678"
            })
            .to_string(),
            Some(&token),
        )
        .await?;
        anyhow::ensure!(
            changed.status() == StatusCode::OK,
            "change-password must succeed: {}",
            changed.status()
        );
        let bytes = axum::body::to_bytes(changed.into_body(), usize::MAX).await?;
        let changed_json: serde_json::Value = serde_json::from_slice(&bytes)?;
        anyhow::ensure!(
            changed_json["must_change_password"] == false,
            "response must clear the flag: {changed_json}"
        );

        let (relogin_status, relogin_json) =
            password_login_json(router, &email, "SenhaNova@12345678").await?;
        anyhow::ensure!(
            relogin_status == StatusCode::OK,
            "relogin with rotated password must succeed: {relogin_status}"
        );
        anyhow::ensure!(
            relogin_json["must_change_password"] == false,
            "flag must stay cleared after rotation: {relogin_json}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_logout_returns_end_session_url_with_id_token_hint() -> anyhow::Result<()> {
        let (idp, config) = mock_idp_config().await?;
        let Some((state, config)) = db_state(config).await? else {
            return Ok(());
        };
        let (user, org_id) = seed_user_org(&state).await?;
        let jti = format!("jti-logout-{}", Uuid::now_v7());
        seed_session(&state, user.id, org_id, &jti, Some("hint-token-164")).await?;
        let token = token_for(&config, &user, &jti, org_id);

        let router = axum::Router::new()
            .nest("/auth", create_auth_router())
            .with_state(state.clone());
        let response =
            post_json(router.clone(), "/auth/logout", String::new(), Some(&token)).await?;
        anyhow::ensure!(
            response.status() == StatusCode::OK,
            "logout with hint should return 200: {}",
            response.status()
        );
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
        let json: serde_json::Value = serde_json::from_slice(&bytes)?;
        let url = json["end_session_url"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing end_session_url"))?;
        anyhow::ensure!(
            url.contains("/oidc/v1/end_session") && url.contains("id_token_hint=hint-token-164"),
            "end-session URL must carry the hint: {url}"
        );

        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        anyhow::ensure!(
            session_repo
                .find_by_jti(&jti)
                .await?
                .is_some_and(|session| !session.is_active),
            "logout must revoke the session"
        );

        // Without an advertised end session endpoint the local logout still succeeds (204).
        idp.set_advertise_end_session(false).await;
        let jti_without_endpoint = format!("jti-logout-{}", Uuid::now_v7());
        seed_session(
            &state,
            user.id,
            org_id,
            &jti_without_endpoint,
            Some("hint-2"),
        )
        .await?;
        let token = token_for(&config, &user, &jti_without_endpoint, org_id);
        let response = post_json(router, "/auth/logout", String::new(), Some(&token)).await?;
        anyhow::ensure!(
            response.status() == StatusCode::NO_CONTENT,
            "logout without end_session_endpoint must be 204: {}",
            response.status()
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
    async fn db_oidc_subject_is_unique() -> anyhow::Result<()> {
        let Some((state, _config)) = db_state(Config::default()).await? else {
            return Ok(());
        };
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let uniq = Uuid::now_v7().simple().to_string();
        let first = user_repo
            .create(User::new(&format!("dup-a-{uniq}@example.test"), "A"))
            .await?;
        let second = user_repo
            .create(User::new(&format!("dup-b-{uniq}@example.test"), "B"))
            .await?;
        let subject = format!("dup-subject-{uniq}");
        anyhow::ensure!(
            user_repo
                .set_oidc_subject_if_absent(first.id, &subject, Utc::now())
                .await?,
            "first subject bind must succeed"
        );
        match user_repo
            .set_oidc_subject_if_absent(second.id, &subject, Utc::now())
            .await
        {
            Err(flora_core::Error::DuplicateEntry(_)) => {}
            other => anyhow::bail!("second bind must violate UNIQUE, got {other:?}"),
        }
        Ok(())
    }
}
