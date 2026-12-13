//! One-time bootstrap route — creates the first organization without an identity provider.
//!
//! `POST /bootstrap` is public and may succeed only once per installation.
//! The guard is a PostgreSQL advisory transaction lock plus a count of
//! non-system organizations; both run inside a single transaction together
//! with every insert, so concurrent or repeated calls cannot create partial
//! state.

use axum::{
    Router,
    extract::{ConnectInfo, State},
    http::{Extensions, HeaderMap, StatusCode, header},
    response::Json,
    routing::{get, post},
};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Executor, Postgres};
use std::net::SocketAddr;
use uuid::Uuid;

use flora_core::error::{Error, Result};
use flora_core::models::{Membership, Organization, Role, Session, User, Workspace};
use flora_core::services::PasswordService;
use flora_core::utils::jwt::{FloraClaims, encode_token};

use super::AppState;

/// Fixed key for the advisory transaction lock guarding one-time bootstrap.
const BOOTSTRAP_LOCK_KEY: i64 = 8_531_971_270_216_327_161;

/// Payload of `POST /bootstrap`.
#[derive(Debug, Deserialize)]
pub struct BootstrapRequest {
    /// Display name of the first organization.
    pub organization_name: String,
    /// E-mail of the initial administrator (normalized to lowercase).
    pub admin_email: String,
    /// Password for the initial administrator (15..1024 characters).
    pub admin_password: String,
}

/// Public, read-only signal consumed by the login screen.
#[derive(Debug, Serialize)]
pub struct BootstrapStatusResponse {
    /// `true` only while no non-system organization exists.
    pub available: bool,
}

/// Successful response of `POST /bootstrap`.
#[derive(Debug, Serialize)]
pub struct BootstrapResponse {
    /// JWT carrying the already organization-scoped session.
    pub session_token: String,
    /// Token lifetime in seconds.
    pub expires_in: u64,
    /// ID of the initial administrator.
    pub user_id: String,
    /// ID of the newly created organization.
    pub organization_id: String,
    /// ID of the initial workspace.
    pub workspace_id: String,
}

/// Row returned by `flora_bootstrap_first_tenant` (spec 221); the id
/// columns are null when `created` is false (installation already exists).
#[derive(Debug, sqlx::FromRow)]
struct BootstrapCreated {
    created: bool,
    organization_id: Option<Uuid>,
    user_id: Option<Uuid>,
    workspace_id: Option<Uuid>,
}

/// Creates the `/bootstrap` sub-router (mounted at `/api/v1/bootstrap`).
pub fn create_bootstrap_router() -> Router<AppState> {
    Router::new()
        .route("/bootstrap", post(bootstrap))
        .route("/bootstrap/status", get(bootstrap_status))
}

/// `GET /bootstrap/status` — public UX signal, never an authorization decision.
///
/// The authoritative guard remains the advisory transaction lock plus the
/// atomic count inside `POST /bootstrap`. `Cache-Control: no-store` prevents
/// proxies and browsers from serving a stale answer; the body intentionally
/// carries only the boolean (no counts, e-mails or other installation data).
async fn bootstrap_status(
    State(state): State<AppState>,
) -> Result<(HeaderMap, Json<BootstrapStatusResponse>)> {
    let available = installation_is_empty(state.db_pool.as_ref()).await?;
    let mut headers = HeaderMap::new();
    let _ = headers.insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    Ok((headers, Json(BootstrapStatusResponse { available })))
}

/// Validates the payload and returns the normalized name, slug and e-mail.
fn validate_request(payload: &BootstrapRequest) -> Result<(String, String, String)> {
    let name = payload.organization_name.trim();
    if name.is_empty() || name.chars().count() > 255 {
        return Err(Error::Validation {
            field: "organization_name".to_owned(),
            message: "organization_name must be 1-255 characters".to_owned(),
        });
    }

    let email = payload.admin_email.trim().to_lowercase();
    let email_valid = email.len() <= 255
        && !email.chars().any(char::is_whitespace)
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !local.starts_with('.')
                && !local.ends_with('.')
                && !local.contains("..")
                && !domain.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && domain.split('.').all(|label| !label.is_empty())
                && !domain.contains('@')
        });
    if !email_valid {
        return Err(Error::Validation {
            field: "admin_email".to_owned(),
            message: "admin_email must be a valid e-mail address".to_owned(),
        });
    }

    let mut slug = String::with_capacity(name.len());
    for ch in name.to_lowercase().chars() {
        if ch.is_alphanumeric() {
            slug.push(ch);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let trimmed_len = slug.trim_end_matches('-').len();
    slug.truncate(trimmed_len);
    if slug.is_empty() {
        slug = format!("org-{}", Uuid::now_v7().simple());
    }

    Ok((name.to_owned(), slug, email))
}

/// Extracts the client IP via the shared trusted-proxy resolution: a
/// trusted forwarding header when present, otherwise the TCP peer.
fn extract_client_ip(
    headers: &HeaderMap,
    trusted_proxy_hops: u8,
    peer: Option<std::net::IpAddr>,
) -> Option<String> {
    crate::middleware::rate_limit::client_ip_from_headers(headers, trusted_proxy_hops)
        .or(peer)
        .map(|ip| crate::middleware::rate_limit::canonical_ip(ip).to_string())
}

/// Checks the same criterion as the authoritative `POST /bootstrap` guard:
/// zero organizations other than the built-in system organization. Orphan
/// users/workspaces do not change the answer. The count runs through the
/// SECURITY DEFINER function (spec 221): under FORCE RLS a pool-direct count
/// on `organizations` without a tenant GUC would always read zero, making
/// the installation look permanently uninitialized.
async fn installation_is_empty<'e, E>(db: E) -> Result<bool>
where
    E: Executor<'e, Database = Postgres>,
{
    let org_count: i64 = sqlx::query_scalar("SELECT flora_count_non_system_organizations()")
        .fetch_one(db)
        .await?;
    Ok(org_count == 0)
}

/// Atomic first-tenant creation behind a SECURITY DEFINER function
/// (spec 221): the advisory lock, the empty-installation guard, and all six
/// inserts run in one transaction owned by `flora_secdef`, so the endpoint
/// also works under FORCE RLS once the pool flips to `flora_app`. Returns
/// `false` when the installation already exists (guard hit, no writes).
#[expect(
    clippy::too_many_arguments,
    reason = "binds the SECURITY DEFINER parameters from the already-grouped bootstrap models"
)]
async fn create_first_tenant(
    state: &AppState,
    org: &Organization,
    user: &User,
    password_hash: &str,
    role: &Role,
    membership: &Membership,
    workspace: &Workspace,
    session: &Session,
) -> Result<bool> {
    let created: BootstrapCreated = sqlx::query_as(
        "SELECT * FROM flora_bootstrap_first_tenant($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23,$24,$25,$26,$27,$28)",
    )
    .bind(BOOTSTRAP_LOCK_KEY)
    .bind(Utc::now())
    .bind(org.id)
    .bind(&org.name)
    .bind(&org.slug)
    .bind(&org.settings)
    .bind(user.id)
    .bind(&user.email)
    .bind(&user.oidc_subject)
    .bind(password_hash)
    .bind(&user.display_name)
    .bind(&user.avatar_url)
    .bind(&user.profile)
    .bind(user.is_active)
    .bind(role.id)
    .bind(&role.name)
    .bind(&role.permissions)
    .bind(&role.description)
    .bind(role.is_builtin)
    .bind(&membership.metadata)
    .bind(workspace.id)
    .bind(&workspace.name)
    .bind(&workspace.description)
    .bind(session.id)
    .bind(&session.jti)
    .bind(session.expires_at)
    .bind(&session.client_ip)
    .bind(&session.user_agent)
    .fetch_one(state.db_pool.as_ref())
    .await
    .map_err(Error::from_sqlx)?;
    if !created.created {
        return Ok(false);
    }
    if created.organization_id != Some(org.id)
        || created.user_id != Some(user.id)
        || created.workspace_id != Some(workspace.id)
    {
        return Err(Error::Database(
            "bootstrap returned inconsistent ids".to_owned(),
        ));
    }
    Ok(true)
}

/// `POST /bootstrap` — initializes an empty installation atomically.
///
/// # Errors
///
/// Returns 422 for invalid input, 409 when the installation is already
/// initialized (or the e-mail/slug is taken), and 500 on database failure.
async fn bootstrap(
    State(state): State<AppState>,
    headers: HeaderMap,
    extensions: Extensions,
    Json(payload): Json<BootstrapRequest>,
) -> Result<(StatusCode, Json<BootstrapResponse>)> {
    let (name, slug, email) = validate_request(&payload)?;
    PasswordService::validate_password(&payload.admin_password, "admin_password")?;
    let password_hash = PasswordService::shared().hash(&payload.admin_password)?;
    let ttl = state.config.app.session_ttl_secs;
    let jti = Uuid::now_v7().to_string();
    let expires_at = Utc::now() + Duration::seconds(i64::try_from(ttl).unwrap_or(3_600));

    let org = Organization::new(&name, &slug);
    let user = User::new(&email, "Admin");
    let mut role = Role::new(org.id, "Admin");
    role.permissions = serde_json::json!(["*"]);
    role.is_builtin = true;
    let membership = Membership::new(user.id, org.id, role.id);
    let workspace = Workspace::new(org.id, "Main Workspace", None);
    let session = Session::new(
        user.id,
        org.id,
        jti.clone(),
        expires_at,
        extract_client_ip(
            &headers,
            state.config.app.trusted_proxy_hops,
            extensions
                .get::<ConnectInfo<SocketAddr>>()
                .map(|info| info.0.ip()),
        ),
        headers
            .get("user-agent")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
    );

    if !create_first_tenant(
        &state,
        &org,
        &user,
        &password_hash,
        &role,
        &membership,
        &workspace,
        &session,
    )
    .await?
    {
        return Err(Error::DuplicateEntry(
            "bootstrap already completed".to_owned(),
        ));
    }

    let claims = FloraClaims::new(user.id, jti, org.id, &email, ttl);
    let token = encode_token(&claims, &state.config.app.jwt_secret);

    tracing::info!(
        organization_id = %org.id,
        user_id = %user.id,
        "Bootstrap completed: first organization and administrator created"
    );

    Ok((
        StatusCode::CREATED,
        Json(BootstrapResponse {
            session_token: token,
            expires_in: ttl,
            user_id: user.id.to_string(),
            organization_id: org.id.to_string(),
            workspace_id: workspace.id.to_string(),
        }),
    ))
}
