//! Holdout: OIDC RP lifecycle hardening (state cookie, refresh rotation,
//! federated logout).
//!
//! Contract source: `zitadel-iam` decision Z06 ("logout federado, rotação de
//! refresh, cookie de `state`") and OAuth 2.1 / OWASP session management.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use flora_api::routes::auth::create_auth_router;
use flora_core::config::Config;
use flora_core::utils::jwt::decode_token;
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;

use super::support::{db_state, request_json, seed_tenant};
use crate::contract::auth::make_test_state;
use crate::oidc_mock::MockOidcIdpServer;

fn no_db_state(config: &Config) -> anyhow::Result<flora_api::state::AppState> {
    let pool = PgPool::connect_lazy("postgresql://localhost/flora_test")?;
    Ok(make_test_state(pool, config))
}

/// `/auth/login` must bind the one-time `state` to the browser via an
/// HttpOnly/SameSite cookie; returning `state` only in JSON enables login CSRF.
#[tokio::test]
async fn holdout_auth_login_binds_state_to_http_only_cookie() -> anyhow::Result<()> {
    let idp = MockOidcIdpServer::start("flora@holdout.test", "holdout-secret").await?;
    let mut config = Config::default();
    idp.issuer_url().clone_into(&mut config.oidc.issuer_url);
    let state = no_db_state(&config)?;
    let router = Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let response = ServiceExt::oneshot(
        router,
        Request::builder().uri("/auth/login").body(Body::empty())?,
    )
    .await?;

    anyhow::ensure!(
        response.status() == StatusCode::OK,
        "login failed with {}",
        response.status()
    );
    let cookies: Vec<String> = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .map(str::to_owned)
        .collect();
    anyhow::ensure!(
        !cookies.is_empty(),
        "login must set a state-binding cookie, got no Set-Cookie header"
    );
    let joined = cookies.join("; ").to_lowercase();
    anyhow::ensure!(
        joined.contains("httponly"),
        "state cookie must be HttpOnly, got {joined}"
    );
    anyhow::ensure!(
        joined.contains("samesite"),
        "state cookie must declare SameSite, got {joined}"
    );
    Ok(())
}

/// A callback whose `state` was not issued to this browser (no cookie) must be
/// rejected before any code exchange.
#[tokio::test]
async fn holdout_auth_callback_requires_state_cookie() -> anyhow::Result<()> {
    let idp = MockOidcIdpServer::start("flora@holdout.test", "holdout-secret").await?;
    let mut config = Config::default();
    idp.issuer_url().clone_into(&mut config.oidc.issuer_url);
    let state = no_db_state(&config)?;
    let router = Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let login = ServiceExt::oneshot(
        router.clone(),
        Request::builder().uri("/auth/login").body(Body::empty())?,
    )
    .await?;
    let bytes = axum::body::to_bytes(login.into_body(), usize::MAX).await?;
    let body: serde_json::Value = serde_json::from_slice(&bytes)?;
    let oauth_state = body["state"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("login response missing state"))?;

    let response = ServiceExt::oneshot(
        router,
        Request::builder()
            .uri(format!(
                "/auth/callback?code=holdout-code&state={oauth_state}"
            ))
            .body(Body::empty())?,
    )
    .await?;

    anyhow::ensure!(
        response.status() == StatusCode::BAD_REQUEST
            || response.status() == StatusCode::UNAUTHORIZED,
        "callback without the state cookie must be rejected with 400/401, got {}",
        response.status()
    );
    Ok(())
}

/// Refresh must rotate the session identity and reject replay of the old token.
#[tokio::test]
#[ignore = "holdout + requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
async fn holdout_auth_refresh_rotates_jti_and_rejects_reuse() -> anyhow::Result<()> {
    let (state, config) = db_state().await?;
    let tenant = seed_tenant(&state, &config, "refresh", &[]).await?;
    let router = Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);

    let (status, body) = request_json(
        router.clone(),
        "POST",
        "/auth/refresh",
        None,
        Some(json!({ "session_token": tenant.token })),
    )
    .await?;
    anyhow::ensure!(status == StatusCode::OK, "refresh failed with {status}");
    let refreshed = body["session_token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("refresh response missing session_token"))?;
    let claims = decode_token(refreshed, &config.app.jwt_secret)?;
    anyhow::ensure!(
        claims.jti != tenant.jti,
        "refresh must rotate the session jti (got {})",
        claims.jti
    );

    let (replay_status, _) = request_json(
        router,
        "POST",
        "/auth/refresh",
        None,
        Some(json!({ "session_token": tenant.token })),
    )
    .await?;
    anyhow::ensure!(
        replay_status == StatusCode::UNAUTHORIZED || replay_status == StatusCode::FORBIDDEN,
        "replayed refresh token must be rejected, got {replay_status}"
    );
    Ok(())
}

/// Logout must be RP-initiated: the response must point at the OP's
/// `end_session_endpoint` with the `id_token_hint` stored for the session.
#[tokio::test]
#[ignore = "holdout + requires Postgres; set FLORA_DATABASE__POSTGRES_URL"]
async fn holdout_auth_logout_returns_federated_end_session_url() -> anyhow::Result<()> {
    let idp = MockOidcIdpServer::start("flora@holdout.test", "holdout-secret").await?;
    let (state, base_config) = db_state().await?;
    let mut config = base_config;
    idp.issuer_url().clone_into(&mut config.oidc.issuer_url);
    let state = make_test_state((*state.db_pool).clone(), &config);
    let tenant = seed_tenant(&state, &config, "logout", &[]).await?;

    let has_id_token_column: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM information_schema.columns
            WHERE table_name = 'sessions' AND column_name = 'id_token_hint'
        )",
    )
    .fetch_one(&*state.db_pool)
    .await?;
    anyhow::ensure!(
        has_id_token_column,
        "sessions must persist the provider id_token_hint for federated logout"
    );

    let id_token = "holdout.id.token";
    let _ = sqlx::query("UPDATE sessions SET id_token_hint = $1 WHERE jti = $2")
        .bind(id_token)
        .bind(&tenant.jti)
        .execute(&*state.db_pool)
        .await?;

    let router = Router::new()
        .nest("/auth", create_auth_router())
        .with_state(state);
    let (status, body) =
        request_json(router, "POST", "/auth/logout", Some(&tenant.token), None).await?;

    anyhow::ensure!(
        status == StatusCode::OK,
        "federated logout must return the OP logout URL, got {status}"
    );
    let logout_url = body["end_session_url"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("logout response missing end_session_url"))?;
    anyhow::ensure!(
        logout_url.contains("/end_session"),
        "end_session_url must target the discovery end_session_endpoint, got {logout_url}"
    );
    anyhow::ensure!(
        logout_url.contains(id_token),
        "end_session_url must carry id_token_hint, got {logout_url}"
    );
    Ok(())
}
