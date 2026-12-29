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
    response::{IntoResponse, Json, Response},
    routing::{get, post},
};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Executor, Postgres};
use std::net::{IpAddr, SocketAddr};
use url::Url;
use uuid::Uuid;

use flora_core::config::Config;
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

/// Default organization name used when no host-derived suggestion applies.
const DEFAULT_ORGANIZATION_NAME: &str = "Flora";

/// Status of one auto-detected configuration area shown by the setup wizard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryStatus {
    /// Detected and ready for this installation or request origin.
    Ok,
    /// Detected, but likely misconfigured for the current access origin.
    NeedsAttention,
    /// Optional integration that is not configured; Flora works without it.
    Optional,
    /// Feature not available in this version of Flora.
    Unavailable,
}

/// One auto-detected configuration check.
///
/// Every field is public, non-secret allowlisted data: booleans encoded as
/// status/current identifiers and public URLs/origins only.
#[derive(Debug, Serialize)]
pub struct DiscoveryCheck {
    /// Stable check identifier consumed by the setup wizard.
    pub id: &'static str,
    /// Current status for this check.
    pub status: DiscoveryStatus,
    /// Safe public current value detected from the environment, when relevant.
    pub current: Option<String>,
    /// Safe suggested value for the current request origin, when applicable.
    pub suggested: Option<String>,
}

/// Request-derived, non-authoritative context used only for suggestions.
///
/// It never authorizes or persists anything: the setup wizard shows these
/// values as editable hints and the operator decides what to keep.
#[derive(Debug, Serialize)]
pub struct DiscoveryDetected {
    /// Origin inferred from the browser `Origin` header or the `Host` header.
    pub request_origin: Option<String>,
    /// Host with explicit non-default port inferred from the request.
    pub request_host: Option<String>,
    /// Whether a valid browser `Origin` header was present.
    pub cross_origin: bool,
    /// Host classification: `local`, `ip` or `domain`.
    pub host_kind: &'static str,
    /// Organization name suggested from the detected host.
    pub suggested_organization_name: String,
}

/// Discovery payload served only while the installation is empty.
#[derive(Debug, Serialize)]
pub struct BootstrapDiscoveryResponse {
    /// Observed request context (suggestion only).
    pub detected: DiscoveryDetected,
    /// Fixed-order capability checks with public non-secret values only.
    pub checks: Vec<DiscoveryCheck>,
}

/// Runtime capabilities observed in `AppState` (not merely config flags).
#[derive(Debug, Clone, Copy, Default)]
struct DiscoveryCapabilities {
    /// `true` only when a search service is actually wired in this process.
    search_available: bool,
    /// `true` only when a realtime messaging backend is wired in this process.
    messaging_available: bool,
}

/// Safe, non-authoritative request context for discovery suggestions.
#[derive(Debug)]
struct RequestContext {
    /// Normalized `scheme://host[:port]` origin, when the request has one.
    origin: Option<String>,
    /// Lowercase `host[:port]` (explicit non-default port only).
    host: Option<String>,
    /// Lowercase hostname without brackets or trailing dot.
    hostname: Option<String>,
    /// `true` only when a valid `Origin` header was used.
    cross_origin: bool,
}

/// Creates the `/bootstrap` sub-router (mounted at `/api/v1/bootstrap`).
pub fn create_bootstrap_router() -> Router<AppState> {
    Router::new()
        .route("/bootstrap", post(bootstrap))
        .route("/bootstrap/status", get(bootstrap_status))
        .route("/bootstrap/discovery", get(bootstrap_discovery))
}

/// Parses and normalizes an exact `http(s)://host[:port]` origin.
///
/// Rejects credentials, non-`http(s)` schemes, paths (other than `/`), queries
/// and fragments. Default ports are normalized away by the URL parser.
fn normalize_origin(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 255 {
        return None;
    }
    let url = Url::parse(trimmed).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    if !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    if url.query().is_some() || url.fragment().is_some() {
        return None;
    }
    if url.path() != "/" && !url.path().is_empty() {
        return None;
    }
    let origin = url.origin().ascii_serialization();
    if origin == "null" {
        return None;
    }
    Some(origin)
}

/// Extracts lowercase `host[:port]` (explicit non-default port only).
fn url_host_port(url: &Url) -> Option<String> {
    let host = url.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        return None;
    }
    Some(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    })
}

/// Extracts a lowercase hostname without IPv6 brackets or trailing dot.
fn url_hostname(url: &Url) -> Option<String> {
    let raw = url.host_str()?;
    let host = raw
        .trim_matches(|c| c == '[' || c == ']')
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if host.is_empty() || host.len() > 253 {
        return None;
    }
    Some(host)
}

/// Derives suggestion-only request context from `Origin`/`Host` headers.
///
/// `Origin` wins when valid; otherwise `Host` is combined with `X-Forwarded-Proto`
/// only when `trusted_proxy_hops > 0` (fail-closed default: never trust it).
fn request_context(headers: &HeaderMap, trusted_proxy_hops: u8) -> RequestContext {
    let from_origin = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .and_then(normalize_origin)
        .and_then(|origin| {
            let url = Url::parse(&origin).ok()?;
            Some(RequestContext {
                origin: Some(origin),
                host: url_host_port(&url),
                hostname: url_hostname(&url),
                cross_origin: true,
            })
        });
    if let Some(context) = from_origin {
        return context;
    }
    let scheme = if trusted_proxy_hops > 0 {
        headers
            .get("x-forwarded-proto")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(',').next())
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| value == "http" || value == "https")
            .unwrap_or_else(|| "http".to_owned())
    } else {
        "http".to_owned()
    };
    headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|host| {
            !host.is_empty() && host.len() <= 255 && !host.contains('/') && !host.contains('@')
        })
        .and_then(|host| normalize_origin(&format!("{scheme}://{host}")))
        .and_then(|origin| {
            let url = Url::parse(&origin).ok()?;
            Some(RequestContext {
                origin: Some(origin),
                host: url_host_port(&url),
                hostname: url_hostname(&url),
                cross_origin: false,
            })
        })
        .unwrap_or(RequestContext {
            origin: None,
            host: None,
            hostname: None,
            cross_origin: false,
        })
}

/// Classifies a detected hostname as `local`, `ip` or `domain`.
fn classify_host(hostname: Option<&str>) -> &'static str {
    let Some(host) = hostname else {
        return "local";
    };
    if host == "localhost" || host.ends_with(".localhost") {
        return "local";
    }
    match host.parse::<IpAddr>() {
        Ok(address) if address.is_loopback() => "local",
        Ok(_) => "ip",
        Err(_) => "domain",
    }
}

/// Suggests an organization name from a domain host (falls back to `Flora`).
fn suggest_organization_name(hostname: Option<&str>) -> String {
    let Some(host) = hostname else {
        return DEFAULT_ORGANIZATION_NAME.to_owned();
    };
    if classify_host(Some(host)) != "domain" {
        return DEFAULT_ORGANIZATION_NAME.to_owned();
    }
    let labels: Vec<&str> = host.split('.').filter(|label| !label.is_empty()).collect();
    let raw_label = match labels.as_slice() {
        [first, rest @ ..] if matches!(*first, "www" | "app" | "api") && !rest.is_empty() => {
            rest[0]
        }
        [first, ..] => first,
        [] => return DEFAULT_ORGANIZATION_NAME.to_owned(),
    };
    let mut words: Vec<String> = Vec::new();
    for part in raw_label
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
    {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            let mut word = String::new();
            word.extend(first.to_uppercase());
            word.push_str(chars.as_str());
            words.push(word);
        }
    }
    let candidate = words.join(" ");
    let candidate: String = candidate.trim().chars().take(60).collect();
    if candidate.is_empty() {
        DEFAULT_ORGANIZATION_NAME.to_owned()
    } else {
        candidate
    }
}

/// Returns whether OIDC has the three fields required to complete token exchange.
///
/// The built-in config defaults leave `client_secret` empty, so a fresh
/// installation reports OIDC as optional instead of falsely "ready".
fn oidc_configured(config: &Config) -> bool {
    !config.oidc.issuer_url.trim().is_empty()
        && !config.oidc.client_id.trim().is_empty()
        && !config.oidc.client_secret.trim().is_empty()
}

/// Builds the `public_url` check (host+port comparison; local hosts exempt).
fn public_url_check(config: &Config, context: &RequestContext, host_kind: &str) -> DiscoveryCheck {
    let base = Url::parse(config.app.base_url.trim()).ok();
    let current = normalize_origin(&config.app.base_url);
    let matches_host = base
        .as_ref()
        .and_then(url_host_port)
        .is_some_and(|base_host| Some(base_host) == context.host);
    let status = if current.is_none() {
        // Never echo a malformed/credentialed value of `base_url` in a public payload.
        DiscoveryStatus::NeedsAttention
    } else if host_kind == "local" || context.host.is_none() || matches_host {
        DiscoveryStatus::Ok
    } else {
        DiscoveryStatus::NeedsAttention
    };
    let suggested = if status == DiscoveryStatus::NeedsAttention {
        if context.cross_origin {
            context.origin.clone()
        } else {
            let scheme = base.as_ref().map_or("http", Url::scheme);
            context
                .host
                .as_ref()
                .map(|host| format!("{scheme}://{host}"))
        }
    } else {
        None
    };
    DiscoveryCheck {
        id: "public_url",
        status,
        current,
        suggested,
    }
}

/// Builds the `cors_origin` check (evaluated only when a browser `Origin` arrived).
fn cors_origin_check(config: &Config, context: &RequestContext) -> DiscoveryCheck {
    if !context.cross_origin {
        return DiscoveryCheck {
            id: "cors_origin",
            status: DiscoveryStatus::Ok,
            current: None,
            suggested: None,
        };
    }
    let allowed = context.origin.as_deref().is_some_and(|candidate| {
        config
            .app
            .cors_origins
            .iter()
            .any(|entry| normalize_origin(entry).as_deref() == Some(candidate))
    });
    if allowed {
        DiscoveryCheck {
            id: "cors_origin",
            status: DiscoveryStatus::Ok,
            current: context.origin.clone(),
            suggested: None,
        }
    } else {
        DiscoveryCheck {
            id: "cors_origin",
            status: DiscoveryStatus::NeedsAttention,
            current: None,
            suggested: context.origin.clone(),
        }
    }
}

/// Builds the `local_password_login` check (lockout warning when no OIDC).
fn local_password_check(config: &Config) -> DiscoveryCheck {
    let enabled = config.oidc.local_password_login_enabled;
    let status = if enabled || oidc_configured(config) {
        DiscoveryStatus::Ok
    } else {
        DiscoveryStatus::NeedsAttention
    };
    DiscoveryCheck {
        id: "local_password_login",
        status,
        current: Some(if enabled { "enabled" } else { "disabled" }.to_owned()),
        suggested: None,
    }
}

/// Builds the `oidc` check (public issuer URL only; never the client secret).
fn oidc_check(config: &Config) -> DiscoveryCheck {
    if oidc_configured(config) {
        DiscoveryCheck {
            id: "oidc",
            status: DiscoveryStatus::Ok,
            current: Some(config.oidc.issuer_url.trim().to_owned()),
            suggested: None,
        }
    } else {
        DiscoveryCheck {
            id: "oidc",
            status: DiscoveryStatus::Optional,
            current: None,
            suggested: None,
        }
    }
}

/// Builds the `storage` check (local is ready; S3 requires its public fields).
fn storage_check(config: &Config) -> DiscoveryCheck {
    let backend = config.storage.backend.trim().to_ascii_lowercase();
    let backend = if backend.is_empty() {
        "local".to_owned()
    } else {
        backend
    };
    let status = match backend.as_str() {
        "local" => DiscoveryStatus::Ok,
        "s3" => {
            let complete = [
                config.storage.s3_endpoint.as_deref(),
                config.storage.s3_bucket.as_deref(),
                config.storage.s3_access_key.as_deref(),
                config.storage.s3_secret_key.as_deref(),
            ]
            .into_iter()
            .all(|value| value.is_some_and(|text| !text.trim().is_empty()));
            if complete {
                DiscoveryStatus::Ok
            } else {
                DiscoveryStatus::NeedsAttention
            }
        }
        _ => DiscoveryStatus::NeedsAttention,
    };
    DiscoveryCheck {
        id: "storage",
        status,
        current: Some(backend),
        suggested: None,
    }
}

/// Builds the `search` check from the runtime capability (not the config flag).
fn search_check(available: bool) -> DiscoveryCheck {
    if available {
        DiscoveryCheck {
            id: "search",
            status: DiscoveryStatus::Ok,
            current: Some("meilisearch".to_owned()),
            suggested: None,
        }
    } else {
        DiscoveryCheck {
            id: "search",
            status: DiscoveryStatus::Optional,
            current: Some("postgres".to_owned()),
            suggested: None,
        }
    }
}

/// Builds the `realtime` check from the runtime capability (not the config flag).
fn realtime_check(available: bool) -> DiscoveryCheck {
    if available {
        DiscoveryCheck {
            id: "realtime",
            status: DiscoveryStatus::Ok,
            current: Some("valkey".to_owned()),
            suggested: None,
        }
    } else {
        DiscoveryCheck {
            id: "realtime",
            status: DiscoveryStatus::Optional,
            current: Some("in_process".to_owned()),
            suggested: None,
        }
    }
}

/// Builds the `hitl` check (HMAC secret configured or disabled).
fn hitl_check(config: &Config) -> DiscoveryCheck {
    DiscoveryCheck {
        id: "hitl",
        status: if config.hitl.hmac_secret.trim().is_empty() {
            DiscoveryStatus::Optional
        } else {
            DiscoveryStatus::Ok
        },
        current: None,
        suggested: None,
    }
}

/// Builds the discovery payload with no optional service wired (test helper).
#[cfg(test)]
fn build_discovery(config: &Config, headers: &HeaderMap) -> BootstrapDiscoveryResponse {
    build_discovery_with_capabilities(config, headers, DiscoveryCapabilities::default())
}

/// Builds the complete discovery payload from config, runtime capabilities and headers.
fn build_discovery_with_capabilities(
    config: &Config,
    headers: &HeaderMap,
    capabilities: DiscoveryCapabilities,
) -> BootstrapDiscoveryResponse {
    let context = request_context(headers, config.app.trusted_proxy_hops);
    let host_kind = classify_host(context.hostname.as_deref());
    let detected = DiscoveryDetected {
        request_origin: context.origin.clone(),
        request_host: context.host.clone(),
        cross_origin: context.cross_origin,
        host_kind,
        suggested_organization_name: suggest_organization_name(context.hostname.as_deref()),
    };
    let checks = vec![
        public_url_check(config, &context, host_kind),
        cors_origin_check(config, &context),
        local_password_check(config),
        oidc_check(config),
        DiscoveryCheck {
            id: "database",
            status: DiscoveryStatus::Ok,
            current: None,
            suggested: None,
        },
        storage_check(config),
        search_check(capabilities.search_available),
        realtime_check(capabilities.messaging_available),
        hitl_check(config),
        DiscoveryCheck {
            id: "email",
            status: DiscoveryStatus::Unavailable,
            current: None,
            suggested: None,
        },
    ];
    BootstrapDiscoveryResponse { detected, checks }
}

/// Builds the standard no-store header map for setup responses.
fn no_store_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    let _ = headers.insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    headers
}

/// `GET /bootstrap/discovery` — public, read-only setup guidance.
///
/// Served only while the installation is empty (same authoritative predicate
/// as `POST /bootstrap`); afterwards it answers `410 Gone` without any
/// configuration data. The payload never carries secrets and every request
/// derived value is a suggestion for the operator to review.
async fn bootstrap_discovery(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match installation_is_empty(state.db_pool.as_ref()).await {
        Ok(true) => {
            let capabilities = DiscoveryCapabilities {
                search_available: state.search_service.is_some(),
                messaging_available: state.messaging_service.is_some(),
            };
            let payload =
                build_discovery_with_capabilities(state.config.as_ref(), &headers, capabilities);
            (no_store_headers(), Json(payload)).into_response()
        }
        Ok(false) => (
            StatusCode::GONE,
            no_store_headers(),
            Json(serde_json::json!({
                "error": "setup_completed",
                "message": "installation already configured"
            })),
        )
            .into_response(),
        Err(error) => {
            let mut response = error.into_response();
            let _ = response.headers_mut().insert(
                header::CACHE_CONTROL,
                header::HeaderValue::from_static("no-store"),
            );
            response
        }
    }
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
    Ok((
        no_store_headers(),
        Json(BootstrapStatusResponse { available }),
    ))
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
    peer: Option<IpAddr>,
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

#[cfg(test)]
#[expect(
    clippy::expect_used,
    reason = "test-only fixtures and assertions: a failure here is a test bug, not a production path"
)]
mod tests {
    use super::*;
    use axum::http::{HeaderName, HeaderValue};

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            let _ = map.insert(
                HeaderName::from_static(name),
                HeaderValue::from_str(value).expect("fixture header value"),
            );
        }
        map
    }

    fn check<'a>(payload: &'a BootstrapDiscoveryResponse, id: &str) -> &'a DiscoveryCheck {
        payload
            .checks
            .iter()
            .find(|item| item.id == id)
            .expect("check id present")
    }

    #[test]
    fn discovery_lists_fixed_checks_and_suggests_flora_on_local_host() {
        let config = Config::default();
        let payload = build_discovery(&config, &headers(&[("host", "127.0.0.1:4173")]));
        assert_eq!(payload.detected.host_kind, "local");
        assert_eq!(payload.detected.suggested_organization_name, "Flora");
        assert_eq!(
            payload.detected.request_origin.as_deref(),
            Some("http://127.0.0.1:4173")
        );
        assert!(!payload.detected.cross_origin);
        let ids: Vec<&str> = payload.checks.iter().map(|item| item.id).collect();
        assert_eq!(
            ids,
            vec![
                "public_url",
                "cors_origin",
                "local_password_login",
                "oidc",
                "database",
                "storage",
                "search",
                "realtime",
                "hitl",
                "email"
            ]
        );
        assert_eq!(check(&payload, "public_url").status, DiscoveryStatus::Ok);
        assert_eq!(check(&payload, "cors_origin").status, DiscoveryStatus::Ok);
        assert_eq!(check(&payload, "database").status, DiscoveryStatus::Ok);
        assert_eq!(
            check(&payload, "email").status,
            DiscoveryStatus::Unavailable
        );
    }

    #[test]
    fn discovery_payload_never_serializes_secret_values() {
        let mut config = Config::default();
        config.app.jwt_secret = "sentinel-jwt-secret".to_owned();
        config.database.postgres_url = "postgres://sentinel:sentinel@db/flora".to_owned();
        config.oidc.issuer_url = "https://id.example.test".to_owned();
        config.oidc.client_id = "sentinel-client-id".to_owned();
        config.oidc.client_secret = "sentinel-oidc-secret".to_owned();
        config.storage.backend = "s3".to_owned();
        config.storage.s3_secret_key = Some("sentinel-s3-secret".to_owned());
        config.hitl.hmac_secret = "sentinel-hmac-secret".to_owned();
        let payload = build_discovery(&config, &headers(&[("host", "flora.example.test")]));
        let text = serde_json::to_string(&payload).expect("serialize discovery");
        for secret in [
            "sentinel-jwt-secret",
            "postgres://sentinel",
            "sentinel-oidc-secret",
            "sentinel-s3-secret",
            "sentinel-client-id",
            "sentinel-hmac-secret",
        ] {
            assert!(!text.contains(secret), "secret leaked: {secret}");
        }
        assert!(text.contains("https://id.example.test"));
        assert_eq!(check(&payload, "oidc").status, DiscoveryStatus::Ok);
    }

    #[test]
    fn discovery_flags_base_url_mismatch_and_suggests_org_from_domain() {
        let mut config = Config::default();
        config.app.base_url = "https://flora.example.test".to_owned();
        let mismatch = build_discovery(
            &config,
            &headers(&[("host", "www.minha-equipe.example.test:8443")]),
        );
        assert_eq!(mismatch.detected.host_kind, "domain");
        assert_eq!(
            mismatch.detected.suggested_organization_name,
            "Minha Equipe"
        );
        let public = check(&mismatch, "public_url");
        assert_eq!(public.status, DiscoveryStatus::NeedsAttention);
        assert_eq!(
            public.suggested.as_deref(),
            Some("https://www.minha-equipe.example.test:8443")
        );

        let matched = build_discovery(&config, &headers(&[("host", "flora.example.test")]));
        assert_eq!(check(&matched, "public_url").status, DiscoveryStatus::Ok);
        assert!(check(&matched, "public_url").suggested.is_none());
    }

    #[test]
    fn discovery_evaluates_cors_only_when_origin_header_is_present() {
        let config = Config::default();
        let allowed = build_discovery(
            &config,
            &headers(&[
                ("origin", "http://127.0.0.1:4173"),
                ("host", "127.0.0.1:3000"),
            ]),
        );
        assert!(allowed.detected.cross_origin);
        assert_eq!(
            allowed.detected.request_origin.as_deref(),
            Some("http://127.0.0.1:4173")
        );
        assert_eq!(check(&allowed, "cors_origin").status, DiscoveryStatus::Ok);

        let denied = build_discovery(
            &config,
            &headers(&[
                ("origin", "https://evil.example.test"),
                ("host", "flora.example.test"),
            ]),
        );
        let cors = check(&denied, "cors_origin");
        assert_eq!(cors.status, DiscoveryStatus::NeedsAttention);
        assert_eq!(cors.suggested.as_deref(), Some("https://evil.example.test"));
    }

    #[test]
    fn discovery_trusts_forwarded_proto_only_with_trusted_proxy_hops() {
        let request = headers(&[
            ("host", "flora.example.test"),
            ("x-forwarded-proto", "https"),
        ]);
        let mut untrusted = Config::default();
        untrusted.app.base_url = "https://flora.example.test".to_owned();
        let untrusted_payload = build_discovery(&untrusted, &request);
        assert_eq!(
            untrusted_payload.detected.request_origin.as_deref(),
            Some("http://flora.example.test")
        );
        assert_eq!(
            check(&untrusted_payload, "public_url").status,
            DiscoveryStatus::Ok
        );

        let mut trusted = Config::default();
        trusted.app.base_url = "https://flora.example.test".to_owned();
        trusted.app.trusted_proxy_hops = 1;
        let trusted_payload = build_discovery(&trusted, &request);
        assert_eq!(
            trusted_payload.detected.request_origin.as_deref(),
            Some("https://flora.example.test")
        );
    }

    #[test]
    fn discovery_reports_lockout_risk_and_optional_integrations() {
        let mut config = Config::default();
        config.oidc.local_password_login_enabled = false;
        config.oidc.issuer_url = String::new();
        config.oidc.client_id = String::new();
        let locked = build_discovery(&config, &headers(&[("host", "localhost:5173")]));
        assert_eq!(
            check(&locked, "local_password_login").status,
            DiscoveryStatus::NeedsAttention
        );
        assert_eq!(check(&locked, "oidc").status, DiscoveryStatus::Optional);

        config.oidc.issuer_url = "https://id.example.test".to_owned();
        config.oidc.client_id = "client".to_owned();
        config.oidc.client_secret = "client-secret".to_owned();
        let sso = build_discovery(&config, &headers(&[("host", "localhost:5173")]));
        assert_eq!(
            check(&sso, "local_password_login").status,
            DiscoveryStatus::Ok
        );
        assert_eq!(check(&sso, "oidc").status, DiscoveryStatus::Ok);
        assert_eq!(
            check(&sso, "oidc").current.as_deref(),
            Some("https://id.example.test")
        );

        config.storage.backend = "s3".to_owned();
        let incomplete = build_discovery(&config, &headers(&[("host", "localhost:5173")]));
        assert_eq!(
            check(&incomplete, "storage").status,
            DiscoveryStatus::NeedsAttention
        );
        config.storage.s3_endpoint = Some("https://s3.example.test".to_owned());
        config.storage.s3_bucket = Some("bucket".to_owned());
        config.storage.s3_access_key = Some("key".to_owned());
        config.storage.s3_secret_key = Some("secret".to_owned());
        let complete = build_discovery(&config, &headers(&[("host", "localhost:5173")]));
        assert_eq!(check(&complete, "storage").status, DiscoveryStatus::Ok);
        assert_eq!(check(&complete, "storage").current.as_deref(), Some("s3"));

        config.storage.backend = "gcs".to_owned();
        let unknown_storage = build_discovery(&config, &headers(&[("host", "localhost:5173")]));
        assert_eq!(
            check(&unknown_storage, "storage").status,
            DiscoveryStatus::NeedsAttention
        );
        config.storage.backend = "local".to_owned();

        config.search.enabled = false;
        config.messaging.enabled = false;
        config.hitl.hmac_secret = String::new();
        let defaults = build_discovery(&config, &headers(&[("host", "localhost:5173")]));
        assert_eq!(check(&defaults, "search").status, DiscoveryStatus::Optional);
        assert_eq!(
            check(&defaults, "search").current.as_deref(),
            Some("postgres")
        );
        assert_eq!(
            check(&defaults, "realtime").status,
            DiscoveryStatus::Optional
        );
        assert_eq!(
            check(&defaults, "realtime").current.as_deref(),
            Some("in_process")
        );
        assert_eq!(check(&defaults, "hitl").status, DiscoveryStatus::Optional);

        config.hitl.hmac_secret = "x".repeat(32);
        // Config flags alone must not mark web search/realtime ready: the
        // runtime capability (wired service) is what the discovery reports.
        config.search.enabled = true;
        config.messaging.enabled = true;
        let flags_only = build_discovery(&config, &headers(&[("host", "localhost:5173")]));
        assert_eq!(
            check(&flags_only, "search").status,
            DiscoveryStatus::Optional
        );
        assert_eq!(
            check(&flags_only, "realtime").status,
            DiscoveryStatus::Optional
        );
        assert_eq!(check(&flags_only, "hitl").status, DiscoveryStatus::Ok);

        let enabled = build_discovery_with_capabilities(
            &config,
            &headers(&[("host", "localhost:5173")]),
            DiscoveryCapabilities {
                search_available: true,
                messaging_available: true,
            },
        );
        assert_eq!(check(&enabled, "search").status, DiscoveryStatus::Ok);
        assert_eq!(check(&enabled, "realtime").status, DiscoveryStatus::Ok);
        assert_eq!(check(&enabled, "hitl").status, DiscoveryStatus::Ok);
    }

    #[test]
    fn discovery_classifies_hosts_and_suggests_names() {
        let config = Config::default();
        let ip = build_discovery(&config, &headers(&[("host", "203.0.113.10:443")]));
        assert_eq!(ip.detected.host_kind, "ip");
        assert_eq!(ip.detected.suggested_organization_name, "Flora");

        let domain = build_discovery(
            &config,
            &headers(&[("host", "equipe-exemplo.example.test")]),
        );
        assert_eq!(domain.detected.host_kind, "domain");
        assert_eq!(
            domain.detected.suggested_organization_name,
            "Equipe Exemplo"
        );

        let www = build_discovery(&config, &headers(&[("host", "www.acme.example.test")]));
        assert_eq!(www.detected.suggested_organization_name, "Acme");

        let local = build_discovery(&config, &headers(&[("host", "localhost:5173")]));
        assert_eq!(local.detected.host_kind, "local");
        assert_eq!(local.detected.suggested_organization_name, "Flora");
    }

    #[test]
    fn discovery_rejects_malformed_or_credentialed_origins_and_hosts() {
        assert!(normalize_origin("javascript:alert(1)").is_none());
        assert!(normalize_origin("http://user:pass@example.test").is_none());
        assert!(normalize_origin("http://example.test/path").is_none());
        assert!(normalize_origin("null").is_none());
        assert_eq!(
            normalize_origin("HTTPS://Example.Test:443/").as_deref(),
            Some("https://example.test")
        );

        let config = Config::default();
        let fallback = build_discovery(
            &config,
            &headers(&[("origin", "null"), ("host", "flora.example.test")]),
        );
        assert_eq!(
            fallback.detected.request_origin.as_deref(),
            Some("http://flora.example.test")
        );
        assert!(!fallback.detected.cross_origin);

        let poisoned = build_discovery(&config, &headers(&[("host", "evil.example.test/path")]));
        assert!(poisoned.detected.request_origin.is_none());
        assert!(poisoned.detected.request_host.is_none());

        let mut poisoned_base = Config::default();
        poisoned_base.app.base_url =
            "https://user:secret-token@evil.example.test/path?api_key=abc".to_owned();
        let base_payload = build_discovery(&poisoned_base, &headers(&[("host", "127.0.0.1:4173")]));
        let public = check(&base_payload, "public_url");
        assert_eq!(public.status, DiscoveryStatus::NeedsAttention);
        assert!(public.current.is_none());
        let serialized = serde_json::to_string(&base_payload).expect("serialize discovery");
        assert!(!serialized.contains("secret-token"));
        assert!(!serialized.contains("api_key"));
    }
}
