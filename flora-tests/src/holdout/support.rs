//! Shared fixtures and HTTP helpers for the WS8 holdout suite.

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, Utc};
use flora_api::state::AppState;
use flora_core::config::Config;
use flora_core::migrations::run_migrations;
use flora_core::models::{Membership, Organization, Permission, Role, Session, User};
use flora_core::repositories::{
    PgMembershipRepository, PgOrganizationRepository, PgRoleRepository, PgSessionRepository,
    PgUserRepository,
};
use flora_core::traits::{
    MembershipRepository, OrganizationRepository, RoleRepository, SessionRepository, UserRepository,
};
use flora_core::utils::jwt::{FloraClaims, encode_token};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use crate::contract::auth::make_test_state;

/// Connects to the holdout database and returns a fully wired [`AppState`].
///
/// The caller is expected to run the ignored holdout tests with a disposable
/// database; migrations are applied idempotently.
pub(super) async fn db_state() -> anyhow::Result<(AppState, Config)> {
    let url = std::env::var("FLORA_DATABASE__POSTGRES_URL")
        .ok()
        .or_else(|| std::env::var("DATABASE_URL").ok())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "FLORA_DATABASE__POSTGRES_URL/DATABASE_URL required for holdout DB tests"
            )
        })?;
    let pool = PgPool::connect(&url).await?;
    run_migrations(&pool).await?;
    let config = Config::default();
    Ok((make_test_state(pool, &config), config))
}

/// One seeded tenant: organization, user, role, membership, session and token.
pub(super) struct TenantFixture {
    /// The seeded organization.
    pub org: Organization,
    /// The seeded user (member of `org`).
    pub user: User,
    /// The seeded org-scoped role.
    pub role: Role,
    /// The session id (`jti`) backing `token`.
    pub jti: String,
    /// A signed Flora session token for `user` in `org`.
    pub token: String,
}

/// Seeds an isolated tenant with the given permissions on its role.
pub(super) async fn seed_tenant(
    state: &AppState,
    config: &Config,
    label: &str,
    permissions: &[Permission],
) -> anyhow::Result<TenantFixture> {
    let pool = (*state.db_pool).clone();
    let uniq = Uuid::now_v7().simple().to_string();
    let user = PgUserRepository::new(pool.clone())
        .create(User::new(
            &format!("holdout-{label}-{uniq}@example.test"),
            "Holdout User",
        ))
        .await?;
    let org = PgOrganizationRepository::new(pool.clone())
        .create(Organization::new(
            &format!("Holdout {label} {uniq}"),
            &format!("holdout-{label}-{uniq}"),
        ))
        .await?;
    let mut role = Role::new(org.id, &format!("HoldoutRole{label}"));
    for permission in permissions {
        role.add_permission(*permission);
    }
    let role = PgRoleRepository::new(pool.clone()).create(role).await?;
    let _membership = PgMembershipRepository::new(pool.clone())
        .create(Membership::new(user.id, org.id, role.id))
        .await?;

    let jti = format!("jti-holdout-{label}-{}", Uuid::now_v7());
    let _session = PgSessionRepository::new(pool)
        .create(session_for(user.id, org.id, &jti, true))
        .await?;
    let token = token_for(config, user.id, &jti, org.id, &user.email);
    Ok(TenantFixture {
        org,
        user,
        role,
        jti,
        token,
    })
}

/// Builds a session row with a fixed `jti`.
pub(super) fn session_for(user_id: Uuid, org_id: Uuid, jti: &str, active: bool) -> Session {
    let now = Utc::now();
    Session {
        id: Uuid::now_v7(),
        user_id,
        organization_id: org_id,
        jti: jti.to_owned(),
        refresh_token_id: None,
        id_token_hint: None,
        client_ip: None,
        user_agent: None,
        expires_at: now + Duration::seconds(3600),
        last_activity_at: now,
        is_active: active,
        created_at: now,
        updated_at: now,
    }
}

/// Signs a Flora session token for the given identity.
pub(super) fn token_for(
    config: &Config,
    user_id: Uuid,
    jti: &str,
    org_id: Uuid,
    email: &str,
) -> String {
    encode_token(
        &FloraClaims::new(
            user_id,
            jti.to_owned(),
            org_id,
            email,
            config.app.session_ttl_secs,
        ),
        &config.app.jwt_secret,
    )
}

/// Sends one HTTP request through `router` and returns status plus JSON body.
pub(super) async fn request_json(
    router: Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> anyhow::Result<(StatusCode, Value)> {
    let method = Method::from_bytes(method.as_bytes())?;
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let request = if let Some(body) = body {
        builder = builder.header("content-type", "application/json");
        builder.body(Body::from(serde_json::to_vec(&body)?))?
    } else {
        builder.body(Body::empty())?
    };
    let response = ServiceExt::oneshot(router, request).await?;
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Ok((status, value))
}
