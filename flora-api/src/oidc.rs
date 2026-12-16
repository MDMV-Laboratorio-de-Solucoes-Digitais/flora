//! OIDC ID-token verification (cycle 024, Seed identity).
//!
//! ID tokens obtained from the token endpoint are verified against the issuer's
//! JWKS before any user is created or any Flora session is issued. Claim checks
//! cover signature, `iss`, `aud`, `exp` and `nonce`.

use std::collections::BTreeMap;

use jsonwebtoken::{
    DecodingKey, Validation, decode, decode_header,
    jwk::{AlgorithmParameters, JwkSet},
};
use serde::{Deserialize, Serialize};
use url::{Host, Url};

use flora_core::config::oidc::OidcConfig;
use flora_core::error::{Error, Result};

use crate::state::oidc_transactions::OidcTransaction;

/// Verified identity claims returned after OIDC code exchange and ID-token verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedOidcIdentity {
    /// Stable provider subject (`sub` claim).
    pub sub: String,
    /// Normalized lowercase user e-mail address.
    pub email: String,
    /// Display name from the `name` claim, or `"User"` when absent/blank.
    pub name: String,
    /// Provider organization id from the configured claim, when extracted.
    /// A selector only: tenant membership in Flora is still required.
    pub idp_org_id: Option<String>,
}

/// Deserializes the `aud` claim, which OIDC allows as a single string or a
/// list of strings (Zitadel emits a list). Audience enforcement itself is
/// done by `jsonwebtoken` validation; this only normalizes the stored claim.
fn de_audience<'de, D>(deserializer: D) -> std::result::Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    match value {
        serde_json::Value::String(single) => Ok(vec![single]),
        serde_json::Value::Array(items) => {
            let mut audiences = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    serde_json::Value::String(entry) => audiences.push(entry),
                    _ => {
                        return Err(<D::Error as serde::de::Error>::custom(
                            "aud entries must be strings",
                        ));
                    }
                }
            }
            Ok(audiences)
        }
        _ => Err(<D::Error as serde::de::Error>::custom(
            "aud must be a string or array of strings",
        )),
    }
}

/// Claims consumed from a verified OIDC ID token.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdTokenClaims {
    /// Stable subject identifier at the provider.
    pub sub: String,
    /// Issuer of the token.
    pub iss: String,
    /// Audience(s) of the token (normalized to a list; see `de_audience`).
    #[serde(deserialize_with = "de_audience")]
    pub aud: Vec<String>,
    /// Expiration time (Unix timestamp).
    pub exp: i64,
    /// One-time nonce bound to the authorization transaction.
    pub nonce: Option<String>,
    /// User email, when provided by the provider.
    #[serde(default)]
    pub email: Option<String>,
    /// Whether the provider verified the email address.
    #[serde(default)]
    pub email_verified: Option<bool>,
    /// Display name, when provided by the provider.
    #[serde(default)]
    pub name: Option<String>,
    /// Provider-specific claims not consumed above (kept for the configured
    /// organization claim; also captures standard extras such as `iat`).
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Provider discovery document (`/.well-known/openid-configuration`).
///
/// Only `issuer` and `jwks_uri` are structurally required; the other endpoints are
/// validated when present and required by the flow that uses them.
#[derive(Debug, Clone, Deserialize)]
pub struct OidcDiscovery {
    /// Provider issuer; must equal the configured issuer.
    pub issuer: String,
    /// Authorization endpoint used by `GET /auth/login`.
    #[serde(default)]
    pub authorization_endpoint: Option<String>,
    /// Token endpoint used for the authorization-code exchange.
    #[serde(default)]
    pub token_endpoint: Option<String>,
    /// Optional userinfo endpoint used to fill claims absent from the ID token.
    #[serde(default)]
    pub userinfo_endpoint: Option<String>,
    /// JWKS endpoint used to verify ID-token signatures.
    pub jwks_uri: String,
    /// Optional RP-initiated logout endpoint.
    #[serde(default)]
    pub end_session_endpoint: Option<String>,
}

/// Verified login result: identity plus the ID token kept for RP-initiated logout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedOidcLogin {
    /// Verified identity claims.
    pub identity: VerifiedOidcIdentity,
    /// Verified ID token, stored server-side as `id_token_hint`.
    pub id_token: String,
}

/// Asymmetric JWS algorithms accepted for provider ID tokens.
///
/// `HS*` is never accepted from a provider JWKS (public keys are not secrets) and
/// `none` is not representable by `jsonwebtoken`.
const ALLOWED_ID_TOKEN_ALGORITHMS: &[jsonwebtoken::Algorithm] = &[
    jsonwebtoken::Algorithm::RS256,
    jsonwebtoken::Algorithm::RS384,
    jsonwebtoken::Algorithm::RS512,
    jsonwebtoken::Algorithm::PS256,
    jsonwebtoken::Algorithm::PS384,
    jsonwebtoken::Algorithm::PS512,
    jsonwebtoken::Algorithm::ES256,
    jsonwebtoken::Algorithm::ES384,
    jsonwebtoken::Algorithm::EdDSA,
];

pub(crate) fn require_endpoint<'a>(value: Option<&'a String>, name: &str) -> Result<&'a str> {
    value
        .map(String::as_str)
        .filter(|endpoint| !endpoint.trim().is_empty())
        .ok_or_else(|| {
            tracing::warn!(endpoint = name, "OIDC discovery missing required endpoint");
            Error::OidcProvider(format!("OIDC discovery missing {name}"))
        })
}

/// Verifies a signed ID token against a JWKS and the expected transaction values.
///
/// `jwks` is passed in so the check is deterministic and testable without a live
/// provider; production callers obtain it with [`fetch_jwks`].
///
/// # Errors
///
/// Returns an OIDC error when the header, signature, issuer, audience, expiry,
/// subject or nonce is missing or invalid.
pub fn verify_id_token(
    token: &str,
    expected_issuer: &str,
    expected_audience: &str,
    expected_nonce: &str,
    jwks: &JwkSet,
) -> Result<IdTokenClaims> {
    verify_id_token_inner(
        token,
        expected_issuer,
        expected_audience,
        expected_nonce,
        jwks,
        false,
    )
}

/// Algoritmo declarado no JWK (`alg`), mapeado para `Algorithm` quando sigável;
/// chaves de encapsulamento/desconhecidas retornam `None` (sem restrição extra).
fn declared_jwk_algorithm(jwk: &jsonwebtoken::jwk::Jwk) -> Option<jsonwebtoken::Algorithm> {
    use jsonwebtoken::Algorithm;
    use jsonwebtoken::jwk::KeyAlgorithm;
    Some(match jwk.common.key_algorithm? {
        KeyAlgorithm::HS256 => Algorithm::HS256,
        KeyAlgorithm::HS384 => Algorithm::HS384,
        KeyAlgorithm::HS512 => Algorithm::HS512,
        KeyAlgorithm::ES256 => Algorithm::ES256,
        KeyAlgorithm::ES384 => Algorithm::ES384,
        KeyAlgorithm::RS256 => Algorithm::RS256,
        KeyAlgorithm::RS384 => Algorithm::RS384,
        KeyAlgorithm::RS512 => Algorithm::RS512,
        KeyAlgorithm::PS256 => Algorithm::PS256,
        KeyAlgorithm::PS384 => Algorithm::PS384,
        KeyAlgorithm::PS512 => Algorithm::PS512,
        KeyAlgorithm::EdDSA => Algorithm::EdDSA,
        _ => return None,
    })
}

/// Implementation shared with unit tests, which use an HS256 fixture JWK.
fn verify_id_token_inner(
    token: &str,
    expected_issuer: &str,
    expected_audience: &str,
    expected_nonce: &str,
    jwks: &JwkSet,
    allow_symmetric: bool,
) -> Result<IdTokenClaims> {
    let header = decode_header(token).map_err(|e| {
        tracing::warn!(error = %e, "Invalid id_token header");
        Error::OidcProvider("id_token header invalid".to_owned())
    })?;
    let kid = header.kid.as_deref().ok_or_else(|| {
        tracing::warn!("id_token header missing kid");
        Error::OidcProvider("id_token header missing kid".to_owned())
    })?;
    let jwk = jwks.find(kid).ok_or_else(|| {
        tracing::warn!("id_token kid not found in JWKS");
        Error::OidcProvider("id_token kid not found in JWKS".to_owned())
    })?;

    // Never accept a symmetric key from a provider JWKS for an ID token.
    if !allow_symmetric && matches!(jwk.algorithm, AlgorithmParameters::OctetKey(_)) {
        tracing::warn!("id_token signed with a symmetric JWK is not accepted");
        return Err(Error::OidcProvider(
            "id_token signed with a symmetric JWK is not accepted".to_owned(),
        ));
    }

    // Explicit allowlist: the header algorithm never selects the verification family
    // by itself. The symmetric fixture is the only HS256 path, and only in tests.
    let algorithm_allowed = ALLOWED_ID_TOKEN_ALGORITHMS.contains(&header.alg)
        || (allow_symmetric && header.alg == jsonwebtoken::Algorithm::HS256);
    if !algorithm_allowed {
        tracing::warn!(alg = ?header.alg, "id_token algorithm not allowed");
        return Err(Error::OidcProvider(
            "id_token algorithm not allowed".to_owned(),
        ));
    }

    // When the JWK declares an intended algorithm, the header must match it:
    // allowlisted-but-undeclared algorithms (e.g. RS512 against an RS256 key)
    // are outside the provider contract (holdout WS8 regression pin).
    if let Some(declared_algorithm) = declared_jwk_algorithm(jwk)
        && declared_algorithm != header.alg
    {
        tracing::warn!(
            alg = ?header.alg,
            declared_alg = ?declared_algorithm,
            "id_token algorithm does not match JWK alg"
        );
        return Err(Error::OidcProvider(
            "id_token algorithm does not match JWK alg".to_owned(),
        ));
    }

    let key = DecodingKey::from_jwk(jwk).map_err(|e| {
        tracing::warn!(error = %e, "Invalid JWK for id_token verification");
        Error::OidcProvider("id_token JWK invalid".to_owned())
    })?;
    let mut validation = Validation::new(header.alg);
    validation.set_issuer(&[expected_issuer]);
    validation.set_audience(&[expected_audience]);
    validation.required_spec_claims.extend([
        "exp".to_owned(),
        "iss".to_owned(),
        "aud".to_owned(),
        "sub".to_owned(),
    ]);

    let data = decode::<IdTokenClaims>(token, &key, &validation).map_err(|e| {
        tracing::warn!(error = %e, "id_token verification failed");
        Error::OidcProvider("id_token verification failed".to_owned())
    })?;

    let claims = data.claims;
    if claims.nonce.as_deref() != Some(expected_nonce) {
        tracing::warn!("id_token nonce mismatch");
        return Err(Error::OidcProvider("id_token nonce mismatch".to_owned()));
    }
    if claims.sub.trim().is_empty() {
        tracing::warn!("id_token missing sub");
        return Err(Error::OidcProvider("id_token missing sub".to_owned()));
    }
    Ok(claims)
}

fn oidc_http_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| {
            tracing::warn!(error = %e, "Failed to initialize OIDC HTTP client");
            Error::OidcProvider("OIDC HTTP client initialization failed".to_owned())
        })
}

fn validate_provider_url(kind: &str, raw: &str) -> Result<Url> {
    let parsed = Url::parse(raw).map_err(|e| {
        tracing::warn!(error = %e, endpoint = kind, "Invalid OIDC endpoint URL");
        Error::OidcProvider(format!(
            "OIDC {kind} must use HTTPS (or loopback HTTP for development)"
        ))
    })?;

    if !parsed.username().is_empty() || parsed.password().is_some() {
        tracing::warn!(endpoint = kind, "OIDC endpoint embeds userinfo credentials");
        return Err(Error::OidcProvider(format!(
            "OIDC {kind} must not embed userinfo credentials"
        )));
    }

    let is_allowed = match parsed.scheme() {
        "https" => parsed.host().is_some(),
        "http" => match parsed.host() {
            Some(Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
            Some(Host::Ipv4(ip)) => ip.is_loopback(),
            Some(Host::Ipv6(ip)) => ip.is_loopback(),
            None => false,
        },
        _ => false,
    };

    if !is_allowed {
        tracing::warn!(endpoint = kind, "OIDC endpoint transport not allowed");
        return Err(Error::OidcProvider(format!(
            "OIDC {kind} must use HTTPS (or loopback HTTP for development)"
        )));
    }

    Ok(parsed)
}

/// Fetches and validates the provider discovery document.
///
/// The discovered issuer must equal `issuer` (trailing slashes ignored), and every
/// endpoint that is present must pass the transport policy: HTTPS, or HTTP only for
/// a strict loopback host, without embedded userinfo.
///
/// # Errors
///
/// Returns an OIDC error when discovery cannot be fetched/parsed or fails issuer or
/// endpoint transport checks.
pub async fn fetch_discovery(issuer: &str) -> Result<OidcDiscovery> {
    let issuer = issuer.trim_end_matches('/');
    let client = oidc_http_client()?;
    let discovery_url = format!("{issuer}/.well-known/openid-configuration");
    let discovery = client.get(&discovery_url).send().await.map_err(|e| {
        tracing::warn!(error = %e, "OIDC discovery request failed");
        Error::OidcProvider("OIDC discovery request failed".to_owned())
    })?;
    if !discovery.status().is_success() {
        tracing::warn!(status = %discovery.status(), "OIDC discovery returned non-success status");
        return Err(Error::OidcProvider(
            "OIDC discovery returned an error status".to_owned(),
        ));
    }
    let metadata: OidcDiscovery = discovery.json().await.map_err(|e| {
        tracing::warn!(error = %e, "Invalid OIDC discovery JSON");
        Error::OidcProvider("invalid OIDC discovery document".to_owned())
    })?;
    let discovered_issuer = metadata.issuer.trim_end_matches('/');
    if discovered_issuer != issuer {
        tracing::warn!("OIDC discovery issuer mismatch");
        return Err(Error::OidcProvider(
            "OIDC discovery issuer mismatch".to_owned(),
        ));
    }

    let _ = validate_provider_url("jwks_uri", &metadata.jwks_uri)?;
    for (kind, endpoint) in [
        (
            "authorization_endpoint",
            metadata.authorization_endpoint.as_deref(),
        ),
        ("token_endpoint", metadata.token_endpoint.as_deref()),
        ("userinfo_endpoint", metadata.userinfo_endpoint.as_deref()),
        (
            "end_session_endpoint",
            metadata.end_session_endpoint.as_deref(),
        ),
    ] {
        if let Some(endpoint) = endpoint.filter(|value| !value.trim().is_empty()) {
            let _ = validate_provider_url(kind, endpoint)?;
        }
    }

    Ok(metadata)
}

async fn fetch_jwks_uri(jwks_uri: &str) -> Result<JwkSet> {
    let client = oidc_http_client()?;
    let jwks_endpoint = validate_provider_url("jwks_uri", jwks_uri)?;

    let response = client.get(jwks_endpoint).send().await.map_err(|e| {
        tracing::warn!(error = %e, "JWKS fetch request failed");
        Error::OidcProvider("JWKS fetch request failed".to_owned())
    })?;
    if !response.status().is_success() {
        tracing::warn!(status = %response.status(), "JWKS fetch returned non-success status");
        return Err(Error::OidcProvider(
            "JWKS fetch returned an error status".to_owned(),
        ));
    }
    let jwks: JwkSet = response.json().await.map_err(|e| {
        tracing::warn!(error = %e, "Invalid JWKS document");
        Error::OidcProvider("invalid JWKS document".to_owned())
    })?;
    Ok(jwks)
}

/// Fetches provider discovery metadata and the JWKS referenced by it.
///
/// # Errors
///
/// Returns an OIDC error when discovery or the JWKS cannot be fetched/parsed,
/// or when discovery metadata / `jwks_uri` fails issuer and transport checks.
pub async fn fetch_jwks(issuer: &str) -> Result<JwkSet> {
    let discovery = fetch_discovery(issuer).await?;
    fetch_jwks_uri(&discovery.jwks_uri).await
}

/// Builds the RP-initiated logout URL from discovery (`end_session_endpoint`).
///
/// # Errors
///
/// Returns an OIDC error when discovery fails, the provider does not advertise an
/// end-session endpoint, or the endpoint URL is invalid.
pub async fn end_session_url(oidc: &OidcConfig, id_token_hint: &str) -> Result<String> {
    let discovery = fetch_discovery(&oidc.issuer_url).await?;
    let endpoint = require_endpoint(
        discovery.end_session_endpoint.as_ref(),
        "end_session_endpoint",
    )?;
    let mut url = Url::parse(endpoint).map_err(|e| {
        tracing::warn!(error = %e, "Invalid OIDC end_session_endpoint");
        Error::OidcProvider("invalid OIDC end_session_endpoint".to_owned())
    })?;
    {
        let mut query = url.query_pairs_mut();
        let _ = query.append_pair("id_token_hint", id_token_hint);
        if let Some(post_logout) = oidc
            .post_logout_redirect_uri
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            let _ = query.append_pair("post_logout_redirect_uri", post_logout);
        }
    }
    Ok(url.into())
}

/// Extracts the configured organization claim from verified ID-token claims.
///
/// The value is a selector only — callers must still prove tenant
/// membership. Returns `None` when the claim name is unset/blank, the claim
/// is absent, is not a string, or is blank after trimming.
fn extract_idp_org_id(claims: &IdTokenClaims, configured_claim: Option<&str>) -> Option<String> {
    let name = configured_claim?.trim();
    if name.is_empty() {
        return None;
    }
    claims
        .extra
        .get(name)?
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Whether the verified ID token lacks the email claims the login gate needs.
fn needs_userinfo_fill(claims: &IdTokenClaims) -> bool {
    let email_missing = claims
        .email
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty);
    claims.email_verified != Some(true) || email_missing
}

/// Fills absent identity claims from a userinfo payload, bound to the
/// verified subject: a payload for a different `sub` is ignored entirely,
/// values already present in the ID token are never overwritten (an
/// explicit `email_verified=false` stays false), and the userinfo
/// `email_verified` verdict is adopted only when it concerns the same
/// address that ends up effective (never paired across sources).
fn apply_userinfo_claims(claims: &mut IdTokenClaims, info: &serde_json::Value) {
    if info["sub"].as_str() != Some(claims.sub.as_str()) {
        tracing::warn!("OIDC userinfo subject mismatch");
        return;
    }
    let info_email = info["email"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_lowercase);
    let id_email = claims
        .email
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_lowercase);
    if id_email.is_none()
        && let Some(email) = info["email"].as_str()
    {
        claims.email = Some(email.to_owned());
    }
    if claims.email_verified.is_none() {
        // Adopt the userinfo verdict only for the same address it concerns:
        // the ID token's email when present, otherwise the userinfo email.
        // Never pair an address from one source with the verdict of another.
        let effective_matches = match (&id_email, &info_email) {
            (Some(id), Some(info)) => id == info,
            (None, Some(_)) => true,
            _ => false,
        };
        if effective_matches {
            claims.email_verified = info["email_verified"].as_bool();
        }
    }
    if claims.name.is_none() {
        claims.name = info["name"].as_str().map(str::to_owned);
    }
    if let Some(entries) = info.as_object() {
        for (key, value) in entries {
            let _ = claims
                .extra
                .entry(key.clone())
                .or_insert_with(|| value.clone());
        }
    }
}

/// Fetches userinfo with the just-issued access token and fills absent
/// claims. Failures only log (presence/status, never payloads): the
/// subsequent gates still decide acceptance from the merged claims.
async fn fill_from_userinfo(
    client: &reqwest::Client,
    discovery: &OidcDiscovery,
    token_body: &serde_json::Value,
    claims: &mut IdTokenClaims,
) {
    let Some(access_token) = token_body["access_token"]
        .as_str()
        .filter(|value| !value.is_empty())
    else {
        tracing::warn!("OIDC userinfo lookup skipped: no access_token in token response");
        return;
    };
    let Some(userinfo_endpoint) = discovery
        .userinfo_endpoint
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    else {
        tracing::warn!("OIDC userinfo lookup skipped: discovery has no userinfo_endpoint");
        return;
    };
    let Ok(userinfo_url) = validate_provider_url("userinfo_endpoint", userinfo_endpoint) else {
        return;
    };
    let response = match client
        .get(userinfo_url)
        .bearer_auth(access_token)
        .send()
        .await
    {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(error = %error, "OIDC userinfo request failed");
            return;
        }
    };
    if !response.status().is_success() {
        tracing::warn!(status = %response.status(), "OIDC userinfo returned non-success status");
        return;
    }
    match response.json().await {
        Ok(info) => apply_userinfo_claims(claims, &info),
        Err(error) => tracing::warn!(error = %error, "Invalid OIDC userinfo JSON"),
    }
}

/// Exchanges an authorization `code` at the provider token endpoint, verifies the
/// returned ID token against Discovery/JWKS, and extracts a normalized identity.
///
/// The token endpoint and `jwks_uri` come from the provider discovery document
/// (never from hardcoded provider paths).
///
/// # Errors
///
/// Returns [`Error::OidcProvider`] if form encoding, discovery, token exchange HTTP
/// call, JWKS fetch, signature/claim verification, or verified `email` extraction
/// fails.
pub async fn exchange_code_and_verify_id_token(
    oidc: &OidcConfig,
    code: &str,
    transaction: &OidcTransaction,
) -> Result<VerifiedOidcLogin> {
    let issuer = oidc.issuer_url.trim_end_matches('/');
    let discovery = fetch_discovery(issuer).await?;
    let token_url = require_endpoint(discovery.token_endpoint.as_ref(), "token_endpoint")?;

    let client = oidc_http_client()?;
    let form_data = serde_urlencoded::to_string([
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", transaction.redirect_uri.as_str()),
        ("client_id", oidc.client_id.as_str()),
        ("client_secret", oidc.client_secret.as_str()),
        ("code_verifier", transaction.code_verifier.as_str()),
    ])
    .map_err(|e| {
        tracing::warn!(error = %e, "Failed to encode OIDC token exchange request");
        Error::OidcProvider("failed to encode OIDC token exchange request".to_owned())
    })?;

    let token_response = client
        .post(token_url)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(form_data)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "OIDC token exchange request failed");
            Error::OidcProvider("OIDC token exchange request failed".to_owned())
        })?;

    if !token_response.status().is_success() {
        tracing::warn!(
            status = %token_response.status(),
            "OIDC token exchange returned non-success status"
        );
        return Err(Error::OidcProvider(
            "OIDC token exchange returned an error status".to_owned(),
        ));
    }

    let token_body: serde_json::Value = token_response.json().await.map_err(|e| {
        tracing::warn!(error = %e, "Invalid OIDC token response JSON");
        Error::OidcProvider("invalid OIDC token response".to_owned())
    })?;

    let id_token = token_body["id_token"].as_str().ok_or_else(|| {
        tracing::warn!("OIDC token response missing id_token");
        Error::OidcProvider("missing id_token".to_owned())
    })?;

    // 024: verify signature + iss/aud/exp/nonce against the provider's JWKS before
    // creating a user or issuing a Flora session.
    let jwks = fetch_jwks_uri(&discovery.jwks_uri).await?;
    let mut claims = verify_id_token(
        id_token,
        issuer,
        oidc.client_id.as_str(),
        transaction.nonce.as_str(),
        &jwks,
    )?;

    // Some providers (Zitadel by default, per OIDC Core) omit profile/email
    // claims from the ID token when an access token is issued. Fill the gaps
    // from userinfo, bound to the verified subject, before applying gates.
    if needs_userinfo_fill(&claims) {
        fill_from_userinfo(&client, &discovery, &token_body, &mut claims).await;
    }

    if claims.email_verified != Some(true) {
        tracing::warn!(
            email_verified = ?claims.email_verified,
            "id_token email is not verified"
        );
        return Err(Error::OidcProvider(
            "id_token email is not verified".to_owned(),
        ));
    }

    let email = claims
        .email
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_lowercase)
        .ok_or_else(|| {
            tracing::warn!("id_token missing email claim");
            Error::OidcProvider("id_token missing email".to_owned())
        })?;

    let name = claims
        .name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("User")
        .to_owned();

    let idp_org_id = extract_idp_org_id(&claims, oidc.idp_org_claim_name());

    Ok(VerifiedOidcLogin {
        identity: VerifiedOidcIdentity {
            sub: claims.sub,
            email,
            name,
            idp_org_id,
        },
        id_token: id_token.to_owned(),
    })
}

#[cfg(test)]
#[expect(
    clippy::expect_used,
    reason = "test-only JWKS/fixture construction: a failure here is a test bug"
)]
mod tests {
    use super::*;
    use base64::Engine;
    use chrono::{Duration, Utc};
    use jsonwebtoken::{EncodingKey, Header, encode};
    use serde_json::json;

    const SECRET: &[u8] = b"flora-oidc-test-secret-0123456789abcdef";
    const KID: &str = "test-key";

    fn jwks() -> JwkSet {
        let k = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(SECRET);
        serde_json::from_value(json!({
            "keys": [{ "kty": "oct", "alg": "HS256", "kid": KID, "k": k }]
        }))
        .expect("valid test JWKS")
    }

    fn token(
        alg: jsonwebtoken::Algorithm,
        kid: &str,
        issuer: &str,
        audience: &str,
        nonce: Option<&str>,
        subject: &str,
    ) -> String {
        let claims = json!({
            "sub": subject,
            "iss": issuer,
            "aud": audience,
            "exp": (Utc::now() + Duration::hours(1)).timestamp(),
            "nonce": nonce,
            "email": "user@example.test",
            "name": "Test User",
        });
        let mut header = Header::new(alg);
        header.kid = Some(kid.to_owned());
        encode(&header, &claims, &EncodingKey::from_secret(SECRET)).expect("valid test token")
    }

    #[test]
    fn verifies_valid_token() {
        let token = token(
            jsonwebtoken::Algorithm::HS256,
            KID,
            "https://issuer.test",
            "flora-client",
            Some("nonce-1"),
            "subject-1",
        );
        let claims = verify_id_token_inner(
            &token,
            "https://issuer.test",
            "flora-client",
            "nonce-1",
            &jwks(),
            true,
        )
        .expect("valid token");
        assert_eq!(claims.sub, "subject-1");
        assert_eq!(claims.email.as_deref(), Some("user@example.test"));
    }

    #[test]
    fn verifies_token_with_audience_array() {
        // Zitadel emits `aud` as a JSON array; a string-only claim struct
        // fails deserialization before validation ever runs.
        let claims = json!({
            "sub": "subject-1",
            "iss": "https://issuer.test",
            "aud": ["flora-client", "other-client"],
            "exp": (Utc::now() + Duration::hours(1)).timestamp(),
            "nonce": "nonce-1",
            "email": "user@example.test",
            "email_verified": true,
            "name": "Test User",
        });
        let mut header = Header::new(jsonwebtoken::Algorithm::HS256);
        header.kid = Some(KID.to_owned());
        let token =
            encode(&header, &claims, &EncodingKey::from_secret(SECRET)).expect("valid test token");
        let verified = verify_id_token_inner(
            &token,
            "https://issuer.test",
            "flora-client",
            "nonce-1",
            &jwks(),
            true,
        )
        .expect("token with audience array");
        assert_eq!(
            verified.aud,
            vec!["flora-client".to_owned(), "other-client".to_owned()]
        );
        assert_eq!(verified.sub, "subject-1");
    }

    #[test]
    fn userinfo_fill_fills_absent_claims_when_subject_matches() {
        let mut claims = claims_with_extra(serde_json::Map::new());
        assert!(needs_userinfo_fill(&claims));
        apply_userinfo_claims(
            &mut claims,
            &json!({
                "sub": "u1",
                "email": "user@example.test",
                "email_verified": true,
                "name": "Test User",
            }),
        );
        assert_eq!(claims.email.as_deref(), Some("user@example.test"));
        assert_eq!(claims.email_verified, Some(true));
        assert_eq!(claims.name.as_deref(), Some("Test User"));
        assert!(!needs_userinfo_fill(&claims));
    }

    #[test]
    fn userinfo_fill_ignores_payload_for_other_subject() {
        let mut claims = claims_with_extra(serde_json::Map::new());
        apply_userinfo_claims(
            &mut claims,
            &json!({
                "sub": "someone-else",
                "email": "user@example.test",
                "email_verified": true,
            }),
        );
        assert_eq!(claims.email, None);
        assert_eq!(claims.email_verified, None);
    }

    #[test]
    fn userinfo_fill_never_overwrites_present_claims() {
        let mut claims = claims_with_extra(serde_json::Map::new());
        claims.email = Some("id-token@example.test".to_owned());
        claims.email_verified = Some(false);
        apply_userinfo_claims(
            &mut claims,
            &json!({
                "sub": "u1",
                "email": "userinfo@example.test",
                "email_verified": true,
            }),
        );
        assert_eq!(claims.email.as_deref(), Some("id-token@example.test"));
        assert_eq!(claims.email_verified, Some(false));
    }

    #[test]
    fn userinfo_fill_does_not_pair_email_across_sources() {
        let mut claims = claims_with_extra(serde_json::Map::new());
        claims.email = Some("id-token@example.test".to_owned());
        apply_userinfo_claims(
            &mut claims,
            &json!({
                "sub": "u1",
                "email": "userinfo@example.test",
                "email_verified": true,
            }),
        );
        // The verdict concerns a different address: not adopted, so the
        // merged claims fail closed at the email_verified gate.
        assert_eq!(claims.email.as_deref(), Some("id-token@example.test"));
        assert_eq!(claims.email_verified, None);
    }

    #[test]
    fn rejects_tampered_token() {
        let mut token = token(
            jsonwebtoken::Algorithm::HS256,
            KID,
            "https://issuer.test",
            "flora-client",
            Some("nonce-1"),
            "subject-1",
        );
        token.push('x');
        assert!(
            verify_id_token_inner(
                &token,
                "https://issuer.test",
                "flora-client",
                "nonce-1",
                &jwks(),
                true,
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_wrong_issuer_audience_or_nonce() {
        let token = token(
            jsonwebtoken::Algorithm::HS256,
            KID,
            "https://issuer.test",
            "flora-client",
            Some("nonce-1"),
            "subject-1",
        );
        assert!(
            verify_id_token_inner(
                &token,
                "https://evil.test",
                "flora-client",
                "nonce-1",
                &jwks(),
                true,
            )
            .is_err()
        );
        assert!(
            verify_id_token_inner(
                &token,
                "https://issuer.test",
                "other-client",
                "nonce-1",
                &jwks(),
                true,
            )
            .is_err()
        );
        assert!(
            verify_id_token_inner(
                &token,
                "https://issuer.test",
                "flora-client",
                "nonce-2",
                &jwks(),
                true,
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_unknown_kid() {
        let token = token(
            jsonwebtoken::Algorithm::HS256,
            "unknown",
            "https://issuer.test",
            "flora-client",
            Some("nonce-1"),
            "subject-1",
        );
        assert!(
            verify_id_token_inner(
                &token,
                "https://issuer.test",
                "flora-client",
                "nonce-1",
                &jwks(),
                true,
            )
            .is_err()
        );
    }

    #[test]
    fn jwks_find_is_kid_aware() {
        let set = jwks();
        assert!(set.find(KID).is_some());
        assert!(set.find("missing").is_none());
    }

    #[test]
    fn verify_id_token_accepts_asymmetric_eddsa_and_rejects_symmetric_jwk() {
        let ed_der: [u8; 48] = [
            0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22,
            0x04, 0x20, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42,
            0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42,
            0x42, 0x42, 0x42, 0x42, 0x42, 0x42,
        ];
        let ed_key = EncodingKey::from_ed_der(&ed_der);
        let mut ed_jwk =
            jsonwebtoken::jwk::Jwk::from_encoding_key(&ed_key, jsonwebtoken::Algorithm::EdDSA)
                .expect("valid Ed25519 JWK");
        ed_jwk.common.key_id = Some("ed-1".to_owned());
        let ed_jwks = JwkSet { keys: vec![ed_jwk] };

        let claims = json!({
            "sub": "ed-sub-1",
            "iss": "https://issuer.test",
            "aud": "flora-client",
            "exp": (Utc::now() + Duration::hours(1)).timestamp(),
            "nonce": "nonce-ed",
            "email": "ed@example.test",
            "name": "Ed User",
        });
        let mut ed_header = Header::new(jsonwebtoken::Algorithm::EdDSA);
        ed_header.kid = Some("ed-1".to_owned());
        let ed_token = encode(&ed_header, &claims, &ed_key).expect("signed EdDSA token");

        let verified = verify_id_token(
            &ed_token,
            "https://issuer.test",
            "flora-client",
            "nonce-ed",
            &ed_jwks,
        )
        .expect("public verify_id_token must accept asymmetric EdDSA JWK");
        assert_eq!(verified.sub, "ed-sub-1");

        let sym_token = token(
            jsonwebtoken::Algorithm::HS256,
            KID,
            "https://issuer.test",
            "flora-client",
            Some("nonce-sym"),
            "sym-sub-1",
        );
        let err = verify_id_token(
            &sym_token,
            "https://issuer.test",
            "flora-client",
            "nonce-sym",
            &jwks(),
        )
        .expect_err("public verify_id_token must reject symmetric JWK");
        assert!(err.to_string().contains("symmetric JWK"));
    }

    #[tokio::test]
    async fn fetch_jwks_rejects_non_localhost_http_jwks_uri() {
        for bad_uri in [
            "http://evil.example.com/keys",
            "http://localhost.evil.com/keys",
            "http://localhost@169.254.169.254/keys",
        ] {
            let server = wiremock::MockServer::start().await;
            wiremock::Mock::given(wiremock::matchers::method("GET"))
                .and(wiremock::matchers::path(
                    "/.well-known/openid-configuration",
                ))
                .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(json!({
                    "issuer": server.uri(),
                    "jwks_uri": bad_uri,
                })))
                .mount(&server)
                .await;

            let err = fetch_jwks(&server.uri())
                .await
                .expect_err("non-localhost http or credentialed jwks_uri must be rejected");
            assert!(
                err.to_string().contains("must use HTTPS")
                    || err.to_string().contains("userinfo credentials")
            );
        }
    }

    #[tokio::test]
    async fn fetch_jwks_rejects_discovery_issuer_mismatch() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path(
                "/.well-known/openid-configuration",
            ))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(json!({
                "issuer": "https://unexpected-issuer.example.test",
                "jwks_uri": format!("{}/oauth/v2/keys", server.uri()),
            })))
            .mount(&server)
            .await;

        let err = fetch_jwks(&server.uri())
            .await
            .expect_err("mismatched discovery issuer must be rejected");
        assert!(err.to_string().contains("issuer mismatch"));
    }

    #[test]
    fn validate_provider_url_enforces_https_or_strict_loopback_host() {
        for good in [
            "https://idp.example.com/oauth/v2/keys",
            "http://localhost:8080/keys",
            "http://127.0.0.1:8080/keys",
            "http://[::1]:8080/keys",
        ] {
            assert!(
                validate_provider_url("jwks_uri", good).is_ok(),
                "should accept {good}"
            );
        }

        for bad in [
            "http://localhost.evil.com/keys",
            "http://127.0.0.1.nip.io/keys",
            "http://localhost@169.254.169.254/keys",
            "http://169.254.169.254/keys",
            "ftp://idp.example.com/keys",
            "/relative/keys",
            "https://",
        ] {
            assert!(
                validate_provider_url("jwks_uri", bad).is_err(),
                "should reject {bad}"
            );
        }
    }

    #[test]
    fn rejects_non_allowlisted_algorithm_before_verification() {
        // HS256 header pointing at an asymmetric JWK: the algorithm allowlist must
        // reject it before any signature verification.
        let ed_der: [u8; 48] = [
            0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22,
            0x04, 0x20, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42,
            0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42, 0x42,
            0x42, 0x42, 0x42, 0x42, 0x42, 0x42,
        ];
        let ed_key = EncodingKey::from_ed_der(&ed_der);
        let mut ed_jwk =
            jsonwebtoken::jwk::Jwk::from_encoding_key(&ed_key, jsonwebtoken::Algorithm::EdDSA)
                .expect("valid Ed25519 JWK");
        ed_jwk.common.key_id = Some("ed-alg".to_owned());
        let ed_jwks = JwkSet { keys: vec![ed_jwk] };
        let token = token(
            jsonwebtoken::Algorithm::HS256,
            "ed-alg",
            "https://issuer.test",
            "flora-client",
            Some("nonce-alg"),
            "subject-alg",
        );
        let err = verify_id_token(
            &token,
            "https://issuer.test",
            "flora-client",
            "nonce-alg",
            &ed_jwks,
        )
        .expect_err("HS256 must not be accepted with an asymmetric JWKS");
        assert!(err.to_string().contains("algorithm not allowed"), "{err}");
    }

    #[tokio::test]
    async fn fetch_discovery_parses_and_validates_endpoints() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path(
                "/.well-known/openid-configuration",
            ))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(json!({
                "issuer": server.uri(),
                "authorization_endpoint": format!("{}/oauth/v2/authorize", server.uri()),
                "token_endpoint": format!("{}/oauth/v2/token", server.uri()),
                "jwks_uri": format!("{}/oauth/v2/keys", server.uri()),
                "end_session_endpoint": format!("{}/oidc/v1/end_session", server.uri()),
            })))
            .mount(&server)
            .await;

        let discovery = fetch_discovery(&server.uri())
            .await
            .expect("valid discovery document");
        let expected_authorize = format!("{}/oauth/v2/authorize", server.uri());
        let expected_end_session = format!("{}/oidc/v1/end_session", server.uri());
        assert_eq!(discovery.issuer, server.uri());
        assert_eq!(
            discovery.authorization_endpoint.as_deref(),
            Some(expected_authorize.as_str())
        );
        assert_eq!(
            discovery.end_session_endpoint.as_deref(),
            Some(expected_end_session.as_str())
        );
    }

    #[tokio::test]
    async fn fetch_discovery_rejects_non_loopback_http_endpoint() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path(
                "/.well-known/openid-configuration",
            ))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(json!({
                "issuer": server.uri(),
                "authorization_endpoint": "http://evil.example.com/authorize",
                "jwks_uri": format!("{}/oauth/v2/keys", server.uri()),
            })))
            .mount(&server)
            .await;

        let err = fetch_discovery(&server.uri())
            .await
            .expect_err("non-loopback http authorization_endpoint must be rejected");
        assert!(err.to_string().contains("must use HTTPS"), "{err}");
    }

    #[tokio::test]
    async fn end_session_url_uses_discovery_endpoint_and_hint() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path(
                "/.well-known/openid-configuration",
            ))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(json!({
                "issuer": server.uri(),
                "jwks_uri": format!("{}/oauth/v2/keys", server.uri()),
                "end_session_endpoint": format!("{}/oidc/v1/end_session", server.uri()),
            })))
            .mount(&server)
            .await;

        let mut oidc = OidcConfig {
            issuer_url: server.uri(),
            ..OidcConfig::default()
        };
        oidc.post_logout_redirect_uri = Some("https://app.example.test/login".to_owned());

        let url = end_session_url(&oidc, "id-token-hint-value")
            .await
            .expect("end-session URL");
        let parsed = Url::parse(&url).expect("valid URL");
        assert_eq!(parsed.path(), "/oidc/v1/end_session");
        let pairs: std::collections::HashMap<String, String> =
            parsed.query_pairs().into_owned().collect();
        assert_eq!(
            pairs.get("id_token_hint").map(String::as_str),
            Some("id-token-hint-value")
        );
        assert_eq!(
            pairs.get("post_logout_redirect_uri").map(String::as_str),
            Some("https://app.example.test/login")
        );
    }

    fn claims_with_extra(extra: serde_json::Map<String, serde_json::Value>) -> IdTokenClaims {
        IdTokenClaims {
            sub: "u1".to_owned(),
            iss: "i".to_owned(),
            aud: vec!["a".to_owned()],
            exp: 0,
            nonce: None,
            email: None,
            email_verified: None,
            name: None,
            extra: extra.into_iter().collect(),
        }
    }

    #[test]
    fn extract_idp_org_id_respects_configuration_and_claim_shape() {
        let present = claims_with_extra(
            json!({ "flora_org": " zitadel-org-1 " })
                .as_object()
                .expect("object")
                .clone(),
        );
        assert_eq!(
            extract_idp_org_id(&present, Some("flora_org")),
            Some("zitadel-org-1".to_owned())
        );
        // Disabled in configuration: no claim is ever read.
        assert_eq!(extract_idp_org_id(&present, None), None);
        assert_eq!(extract_idp_org_id(&present, Some("  ")), None);
        // Configured but absent from the token.
        assert_eq!(extract_idp_org_id(&present, Some("other_claim")), None);
        // Non-string and blank values never resolve.
        let numeric = claims_with_extra(
            json!({ "flora_org": 42 })
                .as_object()
                .expect("object")
                .clone(),
        );
        assert_eq!(extract_idp_org_id(&numeric, Some("flora_org")), None);
        let blank = claims_with_extra(
            json!({ "flora_org": "  " })
                .as_object()
                .expect("object")
                .clone(),
        );
        assert_eq!(extract_idp_org_id(&blank, Some("flora_org")), None);
    }
}
