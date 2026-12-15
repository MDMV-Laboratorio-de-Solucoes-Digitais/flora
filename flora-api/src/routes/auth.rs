//! Authentication routes — OIDC login, logout, token refresh, and callback.
//!
//! Per T019, T023, and T116 (PKCE).

use axum::{
    Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Json, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

use flora_core::error::{Error, Result};
use flora_core::models::{Session, User};
use flora_core::repositories::{PgMembershipRepository, PgSessionRepository, PgUserRepository};
use flora_core::rls::begin_tenant;
use flora_core::services::PasswordService;
use flora_core::traits::{MembershipRepository, SessionRepository, UserRepository};
use flora_core::utils::jwt::{FloraClaims, encode_token};
use flora_core::utils::pkce::{derive_s256_challenge, generate_code_verifier, generate_state};

use crate::extractors::AuthExtractor;
use crate::state::oidc_transactions::OidcTransaction;

use super::AppState;

/// Browser-bound OIDC `state` cookie set by `/auth/login` and required by `/auth/callback`.
const OIDC_STATE_COOKIE: &str = "flora_oidc_state";
/// Cookie path: the auth sub-tree (login sets it, callback consumes it).
const OIDC_STATE_COOKIE_PATH: &str = "/api/v1/auth";
/// Must match the OIDC transaction TTL (600 s).
const OIDC_STATE_COOKIE_TTL_SECS: i64 = 600;

/// `SameSite` value for the state cookie. Split-origin deployments put the
/// web and API on different subdomains under a public suffix (e.g. `qzz.io`
/// on the Public Suffix List), which makes the callback fetch cross-site:
/// browsers withhold `Lax` cookies there, breaking the state binding.
/// `None` requires `Secure`, so it is only used when the deployment is
/// HTTPS; plain-HTTP (local dev) keeps `Lax`.
const fn state_cookie_same_site(secure: bool) -> &'static str {
    if secure { "None" } else { "Lax" }
}

fn state_cookie(state: &str, secure: bool) -> String {
    let mut cookie = format!(
        "{OIDC_STATE_COOKIE}={state}; Path={OIDC_STATE_COOKIE_PATH}; \
         Max-Age={OIDC_STATE_COOKIE_TTL_SECS}; HttpOnly; SameSite={}",
        state_cookie_same_site(secure)
    );
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

fn cleared_state_cookie(secure: bool) -> String {
    let mut cookie = format!(
        "{OIDC_STATE_COOKIE}=; Path={OIDC_STATE_COOKIE_PATH}; Max-Age=0; HttpOnly; SameSite={}",
        state_cookie_same_site(secure)
    );
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|part| {
            let (key, value) = part.trim().split_once('=')?;
            (key == name).then(|| value.to_owned())
        })
}

/// Compares two secrets without an early exit on the first differing byte.
fn constant_time_eq(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right) {
        diff |= a ^ b;
    }
    diff == 0
}

/// Query parameters for auth routes.
#[derive(Debug, Deserialize)]
pub struct AuthQuery {
    /// The redirect URI for the OIDC callback.
    pub redirect_uri: Option<String>,
}

/// Request body for token refresh.
#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    /// The session token to refresh.
    pub session_token: String,
}

/// Request body for local password login.
#[derive(Debug, Deserialize)]
pub struct PasswordLoginRequest {
    /// E-mail of the local account.
    pub email: String,
    /// Plaintext password to verify.
    pub password: String,
}

/// Request body for rotating the local password (spec 191).
#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    /// Current local password, proven before rotation.
    pub current_password: String,
    /// New local password (same policy as provisioning).
    pub new_password: String,
}

/// Request body for selecting an organization context.
#[derive(Debug, Deserialize)]
pub struct SelectOrganizationRequest {
    /// The organization to scope the session to.
    pub organization_id: Uuid,
}

/// Response body for a successful login.
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    /// The new session token.
    pub session_token: String,
    /// Token expiration time in seconds.
    pub expires_in: u64,
    /// The authenticated user's ID.
    pub user_id: String,
}

/// Response body for errors.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    /// The error type.
    pub error: String,
    /// A human-readable error message.
    pub message: String,
}

/// Creates the `/auth` sub-router.
pub fn create_auth_router() -> Router<AppState> {
    Router::new()
        .route("/login", get(login))
        .route("/password/login", post(password_login))
        .route("/callback", get(callback))
        .route("/logout", post(logout))
        .route("/refresh", post(refresh))
        .route("/select-organization", post(select_organization))
        .route("/change-password", post(change_password))
}

/// `GET /auth/login` — Returns the OIDC authorization URL for redirect.
///
/// Generates a PKCE verifier/challenge and state, persists the transaction
/// server-side, and returns an authorize URL including `state`,
/// `code_challenge`, and `code_challenge_method`.
async fn login(
    State(state): State<AppState>,
    Query(params): Query<AuthQuery>,
) -> Result<(
    [(axum::http::HeaderName, String); 1],
    Json<serde_json::Value>,
)> {
    if !state
        .config
        .oidc
        .code_challenge_method
        .eq_ignore_ascii_case("S256")
    {
        return Err(Error::Configuration(
            "oidc.code_challenge_method must be S256".to_owned(),
        ));
    }

    let issuer = state.config.oidc.issuer_url.trim_end_matches('/');
    let discovery = crate::oidc::fetch_discovery(issuer).await?;
    let authorize_endpoint = crate::oidc::require_endpoint(
        discovery.authorization_endpoint.as_ref(),
        "authorization_endpoint",
    )?;
    let client_id = &state.config.oidc.client_id;
    let default_redirect = format!("{}/api/v1/auth/callback", state.config.app.base_url);
    let redirect_uri = params
        .redirect_uri
        .unwrap_or_else(|| default_redirect.clone());
    // 024: exact allowlist — the configured callback plus explicitly allowed URIs.
    if redirect_uri != default_redirect
        && !state
            .config
            .oidc
            .allowed_redirect_uris
            .iter()
            .any(|allowed| allowed == &redirect_uri)
    {
        return Err(Error::OidcProvider(
            "redirect_uri is not allowed".to_owned(),
        ));
    }

    let oauth_state = generate_state();
    let code_verifier = generate_code_verifier();
    let code_challenge = derive_s256_challenge(&code_verifier);
    let nonce = generate_state();

    state
        .oidc_transactions
        .store(
            &oauth_state,
            OidcTransaction {
                code_verifier,
                redirect_uri: redirect_uri.clone(),
                nonce: nonce.clone(),
            },
        )
        .await?;

    let scope = state.config.oidc.scopes.join(" ");
    let mut auth_url = Url::parse(authorize_endpoint)
        .map_err(|e| Error::Configuration(format!("invalid oidc authorization_endpoint: {e}")))?;
    let _ = auth_url
        .query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("response_type", "code")
        .append_pair("scope", &scope)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("state", &oauth_state)
        .append_pair("code_challenge", &code_challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("nonce", &nonce);

    tracing::info!(redirect_uri = %redirect_uri, "OIDC login initiated with PKCE");

    let secure = state.config.app.base_url.starts_with("https://");
    Ok((
        [(header::SET_COOKIE, state_cookie(&oauth_state, secure))],
        Json(serde_json::json!({
            "authorization_url": auth_url.as_str(),
            "state": oauth_state,
            "next_step": "redirect_user_to_authorization_url"
        })),
    ))
}

/// `GET /auth/callback` — Handles the OIDC callback from Zitadel.
///
/// Validates and consumes the stored PKCE/state transaction, exchanges the
/// authorization code for tokens with `code_verifier`, enforces active account
/// and subject consistency, creates or finds the user, and issues a Flora
/// session JWT.
async fn callback(
    State(state): State<AppState>,
    Query(params): Query<OidcCallbackParams>,
    headers: HeaderMap,
) -> Result<(
    [(axum::http::HeaderName, String); 1],
    Json<serde_json::Value>,
)> {
    let code = params.code.as_deref().ok_or(Error::Unauthorized)?;
    let oauth_state = params.state.as_deref().ok_or(Error::Unauthorized)?;

    let transaction = state
        .oidc_transactions
        .consume(oauth_state)
        .await?
        .ok_or(Error::Unauthorized)?;

    // G6: the transaction is single-use and must belong to this browser. The cookie
    // is checked after consumption so a mismatched state is burned, not replayable.
    let cookie_state = cookie_value(&headers, OIDC_STATE_COOKIE);
    if !cookie_state
        .as_deref()
        .is_some_and(|value| constant_time_eq(value, oauth_state))
    {
        return Err(Error::Unauthorized);
    }

    let login =
        crate::oidc::exchange_code_and_verify_id_token(&state.config.oidc, code, &transaction)
            .await?;
    let identity = login.identity;
    let id_token = login.id_token;
    let sub = identity.sub;
    let email = identity.email;
    let name = identity.name;
    let idp_org_id = identity.idp_org_id;

    let user = resolve_oidc_user(&state, &sub, &email, &name).await?;

    if !user.is_active {
        return Err(Error::Unauthorized);
    }

    // Create a session record.
    let session_repo = PgSessionRepository::new((*state.db_pool).clone());
    let jti = Uuid::now_v7().to_string();
    let ttl = state.config.app.session_ttl_secs;

    // IdP→tenant pre-resolution (spec 209): a mapped org only counts with DB
    // membership; anything else keeps the pre-selection nil session below.
    let mut org_id = Uuid::nil();
    if let Some(idp_org) = idp_org_id.as_deref()
        && let Some(resolved) =
            crate::tenant::resolve_idp_tenant_org(&state, user.id, idp_org).await?
    {
        org_id = resolved;
        tracing::info!(
            user_id = %user.id,
            organization_id = %org_id,
            "OIDC login resolved mapped tenant organization"
        );
    }

    let now = chrono::Utc::now();
    let expires_at = now + chrono::Duration::seconds(ttl.cast_signed());
    let session = Session {
        id: Uuid::now_v7(),
        user_id: user.id,
        organization_id: org_id,
        jti: jti.clone(),
        refresh_token_id: None,
        id_token_hint: Some(id_token),
        client_ip: None,
        user_agent: None,
        expires_at,
        last_activity_at: now,
        is_active: true,
        created_at: now,
        updated_at: now,
    };
    let _session = session_repo.create(session).await?;

    let flora_claims = FloraClaims::new(user.id, jti, org_id, &user.email, ttl);
    let jwt = encode_token(&flora_claims, &state.config.app.jwt_secret);

    let secure = state.config.app.base_url.starts_with("https://");
    let mut body = serde_json::json!({
        "session_token": jwt,
        "expires_in": ttl,
        "user_id": user.id.to_string(),
        "next_step": if org_id.is_nil() {
            "select_or_create_organization"
        } else {
            "authenticated"
        }
    });
    if !org_id.is_nil() {
        body["organization_id"] = serde_json::json!(org_id.to_string());
    }
    Ok((
        [(header::SET_COOKIE, cleared_state_cookie(secure))],
        Json(body),
    ))
}

/// Creates or resolves the PostgreSQL user for a verified OIDC identity.
///
/// Identity binds on provider subject (024), rejecting email collisions
/// against an existing account bound to a different subject.
///
/// # Errors
///
/// Returns `Unauthorized` for subject conflicts and propagates repository errors.
async fn resolve_oidc_user(state: &AppState, sub: &str, email: &str, name: &str) -> Result<User> {
    let user_repo = PgUserRepository::new((*state.db_pool).clone());
    if let Some(existing) = user_repo.find_by_oidc_subject(sub).await? {
        tracing::info!(user_id = %existing.id, oidc_subject = %sub, "Existing user logged in via OIDC");
        return Ok(existing);
    }
    if let Some(existing) = user_repo.find_by_email(email).await? {
        match existing.oidc_subject.as_deref() {
            Some(bound_sub) if bound_sub == sub => {}
            Some(_) => return Err(Error::Unauthorized),
            None => {
                let bound = user_repo
                    .set_oidc_subject_if_absent(existing.id, sub, chrono::Utc::now())
                    .await?;
                if !bound {
                    return Err(Error::Unauthorized);
                }
            }
        }
        tracing::info!(user_id = %existing.id, email = %email, oidc_subject = %sub, "Existing user matched by email via OIDC");
        return Ok(existing);
    }
    let mut new_user = User::new(email, name);
    new_user.oidc_subject = Some(sub.to_owned());
    // G1: the UNIQUE index may reject a concurrent first login for the same
    // subject; re-read the winner instead of failing the request.
    match user_repo.create(new_user).await {
        Ok(created_user) => {
            tracing::info!(user_id = %created_user.id, email = %email, oidc_subject = %sub, "New user registered via OIDC");
            Ok(created_user)
        }
        Err(Error::DuplicateEntry(_)) => user_repo
            .find_by_oidc_subject(sub)
            .await?
            .ok_or(Error::Unauthorized),
        Err(error) => Err(error),
    }
}

/// `POST /auth/change-password` — Rotates the authenticated user's local password.
///
/// Requires a verified session. The current password must match the stored
/// hash (dummy-verified, so unknown/OIDC-only accounts get the same 401) and
/// the new password must satisfy the shared policy. On success every other
/// session of the user is revoked first (spec 193), then the hash is
/// replaced with a compare-and-swap on the verified hash and
/// `must_change_password` cleared atomically (spec 191). The current session
/// stays valid — the caller just proved possession of the old credential.
async fn change_password(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<Json<serde_json::Value>> {
    PasswordService::validate_password(&req.new_password, "new_password")?;
    let user_repo = PgUserRepository::new((*state.db_pool).clone());
    let user = user_repo.find_by_id_for_password_auth(auth.user_id).await?;
    let stored_hash = user
        .as_ref()
        .and_then(|found| found.password_hash.as_deref());
    let current_ok = PasswordService::shared().verify_or_dummy(&req.current_password, stored_hash);
    if !current_ok || user.is_none() || stored_hash.is_none() {
        return Err(Error::InvalidCredentials);
    }
    let user = user.ok_or(Error::InvalidCredentials)?;
    let was_forced = user.must_change_password;
    let expected_hash = user
        .password_hash
        .as_deref()
        .ok_or(Error::InvalidCredentials)?;
    // Revoke every other session before rotating: if this fails, nothing has
    // changed yet; if the CAS below loses a concurrent rotation race, the
    // other sessions are already dead and this session can retry (spec 193).
    let session_repo = PgSessionRepository::new((*state.db_pool).clone());
    let revoked_count = session_repo
        .revoke_all_for_user_except_jti(user.id, &auth.claims.jti)
        .await?;
    let new_hash = PasswordService::shared().hash(&req.new_password)?;
    let updated = user_repo
        .replace_password_hash_via_definer(user.id, expected_hash, &new_hash, chrono::Utc::now())
        .await?;
    if !updated {
        return Err(Error::InvalidCredentials);
    }
    tracing::info!(
        user_id = %user.id,
        revoked_sessions = revoked_count,
        was_forced,
        "audit password_change_completed"
    );
    Ok(Json(serde_json::json!({
        "must_change_password": false,
        "revoked_sessions": revoked_count
    })))
}

/// `POST /auth/logout` — Revokes the current session and returns the RP-initiated
/// logout URL when the session carries an `id_token_hint` and the OP advertises
/// `end_session_endpoint`. Returns `204` when there is nothing to redirect to.
async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<Response> {
    let mut end_session_url = None;
    if let Some(auth_header) = headers.get("authorization")
        && let Ok(token) = auth_header.to_str()
        && let Some(jwt) = token.strip_prefix("Bearer ")
        && let Ok(claims) = flora_core::utils::jwt::decode_token(jwt, &state.config.app.jwt_secret)
    {
        // C046/C2: revoke only the session whose jti is in this token. The previous
        // code discarded a find_by_jti lookup and revoked ALL sessions, which logged
        // the user out of every device — logout means "this session" by default
        // (OWASP Session Management CS; "logout everywhere" is a separate action).
        // Revoking the jti invalidates the token because verify_bearer_token checks
        // session.is_active against the DB on every request.
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let hint = session_repo
            .find_by_jti(&claims.jti)
            .await?
            .and_then(|session| session.id_token_hint);
        let revoked = state.session_service.revoke_session(&claims.jti).await?;
        tracing::info!(user_id = %claims.user_id(), revoked, "User session logged out");

        // G2: local logout already succeeded; a discovery failure must not undo it.
        if let Some(hint) = hint {
            match crate::oidc::end_session_url(&state.config.oidc, &hint).await {
                Ok(url) => end_session_url = Some(url),
                Err(error) => {
                    tracing::warn!(error = %error, "Could not build OIDC end-session URL");
                }
            }
        }
    }

    end_session_url.map_or_else(
        || Ok(StatusCode::NO_CONTENT.into_response()),
        |url| Ok(Json(serde_json::json!({ "end_session_url": url })).into_response()),
    )
}

/// `POST /auth/refresh` — Rotates the session: validates the current session, issues
/// a new `jti`, revokes the previous one, and returns a token for the new session.
async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<serde_json::Value>> {
    let claims =
        flora_core::utils::jwt::decode_token(&req.session_token, &state.config.app.jwt_secret)
            .map_err(|_| Error::SessionExpired)?;

    let session_repo = PgSessionRepository::new((*state.db_pool).clone());
    let current = session_repo
        .find_by_jti(&claims.jti)
        .await?
        .ok_or(Error::SessionExpired)?;

    if !current.is_active || current.expires_at <= chrono::Utc::now() {
        return Err(Error::SessionExpired);
    }

    // Session-derived authority derives from the verified membership, not
    // from a still-valid session alone: a removed member must not mint a
    // fresh token via refresh (holdout WS8 contract). Nil-org sessions
    // (pre-select-organization) skip this check; select-organization
    // enforces membership when binding the org.
    if !current.organization_id.is_nil() {
        let membership = PgMembershipRepository::new((*state.db_pool).clone())
            .find_by_user_and_organization(current.user_id, current.organization_id)
            .await?;
        if membership.is_none() {
            return Err(Error::SessionExpired);
        }
    }

    // G3: rotate the jti. The previous jti is kept as refresh_token_id (rotation
    // chain) and its session is revoked, so replaying the old token fails.
    let ttl = state.config.app.session_ttl_secs;
    let now = chrono::Utc::now();
    let new_jti = Uuid::now_v7().to_string();
    let rotated = Session {
        id: Uuid::now_v7(),
        user_id: current.user_id,
        organization_id: current.organization_id,
        jti: new_jti.clone(),
        refresh_token_id: Some(current.jti.clone()),
        id_token_hint: current.id_token_hint.clone(),
        client_ip: current.client_ip.clone(),
        user_agent: current.user_agent.clone(),
        expires_at: now + chrono::Duration::seconds(ttl.cast_signed()),
        last_activity_at: now,
        is_active: true,
        created_at: now,
        updated_at: now,
    };
    let created = session_repo.create(rotated).await?;
    session_repo.revoke(current.id).await?;

    let new_claims = FloraClaims::new(
        created.user_id,
        new_jti,
        created.organization_id,
        &claims.email,
        ttl,
    );
    let new_token = encode_token(&new_claims, &state.config.app.jwt_secret);

    Ok(Json(serde_json::json!({
        "session_token": new_token,
        "expires_in": ttl,
        "user_id": created.user_id.to_string()
    })))
}

/// `POST /auth/select-organization` — Bind the authenticated session to an organization.
///
/// Validates membership, revokes the current session, and issues a new
/// organization-scoped session/JWT (rotated `jti`).
async fn select_organization(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<SelectOrganizationRequest>,
) -> Result<Json<serde_json::Value>> {
    if req.organization_id.is_nil() {
        return Err(Error::Validation {
            field: "organization_id".to_string(),
            message: "organization_id must not be nil".to_string(),
        });
    }

    let session_repo = PgSessionRepository::new((*state.db_pool).clone());
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());

    let current = session_repo
        .find_by_jti(&auth.claims.jti)
        .await?
        .ok_or(Error::SessionExpired)?;
    if !current.is_active || current.user_id != auth.user_id {
        return Err(Error::SessionExpired);
    }

    let ttl = state.config.app.session_ttl_secs;
    let jti = Uuid::now_v7().to_string();
    let now = chrono::Utc::now();
    let expires_at = now + chrono::Duration::seconds(ttl.cast_signed());
    let session = Session {
        id: Uuid::now_v7(),
        user_id: auth.user_id,
        organization_id: req.organization_id,
        jti: jti.clone(),
        refresh_token_id: None,
        id_token_hint: current.id_token_hint.clone(),
        client_ip: current.client_ip,
        user_agent: current.user_agent,
        expires_at,
        last_activity_at: now,
        is_active: true,
        created_at: now,
        updated_at: now,
    };

    // The requested organization is a selector, never proof: membership is
    // verified before a tenant transaction is opened with its GUC.
    let _membership = membership_repo
        .find_by_user_and_organization(auth.user_id, req.organization_id)
        .await?
        .ok_or_else(|| Error::Forbidden("Not a member of this organization".to_string()))?;

    let mut tx = begin_tenant(&state.db_pool, req.organization_id).await?;
    let outcome = async { session_repo.create_in_tx(tx.executor(), session).await }.await;
    let _session = match outcome {
        Ok(created) => {
            tx.reassert().await?;
            tx.commit().await?;
            created
        }
        Err(err) => {
            let _ = tx.rollback().await;
            return Err(err);
        }
    };

    // Revoke the pre-org session (`organization_id = Uuid::nil()`) only after the new
    // org-scoped membership and session commit succeeds.
    session_repo.revoke(current.id).await?;

    let claims = FloraClaims::new(auth.user_id, jti, req.organization_id, &auth.email, ttl);
    let token = encode_token(&claims, &state.config.app.jwt_secret);

    tracing::info!(user_id = %auth.user_id, org_id = %req.organization_id, "Organization selected; session rotated");
    Ok(Json(serde_json::json!({
        "session_token": token,
        "expires_in": ttl,
        "user_id": auth.user_id.to_string(),
        "organization_id": req.organization_id.to_string()
    })))
}

/// Query parameters for the OIDC callback.
#[derive(Debug, Deserialize)]
pub struct OidcCallbackParams {
    /// The authorization code from the OIDC provider.
    pub code: Option<String>,
    /// The state parameter for CSRF/PKCE transaction binding.
    pub state: Option<String>,
    /// Unused optional query parameter retained for OAuth callback compatibility;
    /// the stored login transaction `redirect_uri` is authoritative during token exchange.
    pub redirect_uri: Option<String>,
}

/// `POST /auth/password/login` — local fallback when no `IdP` is available.
///
/// Returns the same session payload as the OIDC callback. Unknown users,
/// users without a local password and wrong passwords all return the same 401.
async fn password_login(
    State(state): State<AppState>,
    Json(req): Json<PasswordLoginRequest>,
) -> Result<Json<serde_json::Value>> {
    // G7: with an authoritative external OP this path bypasses its MFA/passkey
    // policy; Seed/bootstrap keeps it enabled by default.
    if !state.config.oidc.local_password_login_enabled {
        return Err(Error::Forbidden(
            "local password login is disabled".to_owned(),
        ));
    }
    let email = req.email.trim().to_lowercase();
    let user_repo = PgUserRepository::new((*state.db_pool).clone());
    // `*` é opt-in temporário: apenas administradores e no máximo uma sessão.
    let user = if email == "*" && state.config.bootstrap.wildcard_active() {
        flora_core::services::find_wildcard_admin(state.db_pool.as_ref()).await?
    } else {
        user_repo.find_for_password_auth_by_email(&email).await?
    };
    let stored_hash = user
        .as_ref()
        .and_then(|found| found.password_hash.as_deref());
    let password_ok = PasswordService::shared().verify_or_dummy(&req.password, stored_hash);
    // Motivo interno para auditoria (spec 197): a resposta segue o 401 uniforme.
    let reject_reason = if user.is_none() {
        Some("unknown_user")
    } else if user.as_ref().is_none_or(|found| !found.is_active) {
        Some("inactive_user")
    } else if !password_ok {
        Some(if stored_hash.is_none() {
            "no_password_hash"
        } else {
            "wrong_password"
        })
    } else {
        None
    };
    if let Some(reason) = reject_reason {
        tracing::info!(reason, "audit password_login_failed");
        return Err(Error::InvalidCredentials);
    }
    let user = user.ok_or(Error::InvalidCredentials)?;
    if email == "*"
        && state.config.bootstrap.wildcard_active()
        && !flora_core::services::try_consume_wildcard(state.db_pool.as_ref(), user.id).await?
    {
        tracing::info!(user_id = %user.id, reason = "wildcard_consumed", "audit password_login_failed");
        return Err(Error::InvalidCredentials);
    }

    let session_repo = PgSessionRepository::new((*state.db_pool).clone());
    let jti = Uuid::now_v7().to_string();
    let ttl = state.config.app.session_ttl_secs;
    let now = chrono::Utc::now();
    let expires_at = now + chrono::Duration::seconds(ttl.cast_signed());
    let session = Session {
        id: Uuid::now_v7(),
        user_id: user.id,
        organization_id: Uuid::nil(),
        jti: jti.clone(),
        refresh_token_id: None,
        id_token_hint: None,
        client_ip: None,
        user_agent: None,
        expires_at,
        last_activity_at: now,
        is_active: true,
        created_at: now,
        updated_at: now,
    };
    let _session = session_repo.create(session).await?;

    tracing::info!(
        user_id = %user.id,
        must_change_password = user.must_change_password,
        "audit password_login_succeeded"
    );
    let claims = FloraClaims::new(user.id, jti, Uuid::nil(), &user.email, ttl);
    let jwt = encode_token(&claims, &state.config.app.jwt_secret);
    Ok(Json(serde_json::json!({
        "session_token": jwt,
        "expires_in": ttl,
        "user_id": user.id.to_string(),
        "must_change_password": user.must_change_password,
        "next_step": "select_or_create_organization"
    })))
}

#[cfg(test)]
mod tests {
    use super::{cleared_state_cookie, state_cookie};

    #[test]
    fn secure_state_cookie_uses_samesite_none_for_cross_site_callback() {
        let cookie = state_cookie("state-value", true);
        assert!(cookie.contains("flora_oidc_state=state-value"), "{cookie}");
        assert!(cookie.contains("SameSite=None"), "{cookie}");
        assert!(cookie.contains("; Secure"), "{cookie}");
        assert!(!cookie.contains("SameSite=Lax"), "{cookie}");
    }

    #[test]
    fn insecure_state_cookie_keeps_lax_for_local_http() {
        let cookie = state_cookie("state-value", false);
        assert!(cookie.contains("SameSite=Lax"), "{cookie}");
        assert!(!cookie.contains("SameSite=None"), "{cookie}");
        assert!(!cookie.contains("; Secure"), "{cookie}");
    }

    #[test]
    fn cleared_cookie_mirrors_same_site_attributes() {
        let cleared = cleared_state_cookie(true);
        assert!(cleared.contains("SameSite=None"), "{cleared}");
        assert!(cleared.contains("; Secure"), "{cleared}");
        assert!(cleared.contains("Max-Age=0"), "{cleared}");
    }
}
