//! OIDC / Zitadel configuration.

use serde::{Deserialize, Serialize};

/// Configuration for OIDC / Zitadel authentication.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OidcConfig {
    /// Zitadel issuer URL (e.g., <https://zitadel.example.com>).
    pub issuer_url: String,
    /// Zitadel client ID.
    pub client_id: String,
    /// Zitadel client secret.
    pub client_secret: String,
    /// `OAuth2` scopes to request (default: [`openid`, `profile`, `email`]).
    pub scopes: Vec<String>,
    /// PKCE code challenge method (default: "S256").
    pub code_challenge_method: String,
    /// Additional exact-match redirect URIs accepted by `/auth/login`.
    /// The configured application callback is always allowed without listing it here.
    #[serde(default)]
    pub allowed_redirect_uris: Vec<String>,
    /// Optional `post_logout_redirect_uri` sent on RP-initiated logout.
    /// It must be registered at the provider; unset means the provider's own page.
    #[serde(default)]
    pub post_logout_redirect_uri: Option<String>,
    /// Whether the local Argon2id password endpoint stays mounted.
    ///
    /// `true` for Seed/bootstrap/recovery. Set `false` when an external OP is
    /// authoritative: the local path bypasses the OP's MFA/passkey policy.
    #[serde(default = "default_local_password_login_enabled")]
    pub local_password_login_enabled: bool,
}

const fn default_local_password_login_enabled() -> bool {
    true
}

impl Default for OidcConfig {
    fn default() -> Self {
        Self {
            issuer_url: std::env::var("ZITADEL_ISSUER_URL")
                .unwrap_or_else(|_| "http://localhost:8080".to_owned()),
            client_id: std::env::var("ZITADEL_CLIENT_ID")
                .unwrap_or_else(|_| "flora@localhost".to_owned()),
            client_secret: std::env::var("ZITADEL_CLIENT_SECRET").unwrap_or_default(),
            scopes: vec![
                "openid".to_owned(),
                "profile".to_owned(),
                "email".to_owned(),
            ],
            code_challenge_method: "S256".to_owned(),
            allowed_redirect_uris: Vec::new(),
            post_logout_redirect_uri: None,
            local_password_login_enabled: true,
        }
    }
}

impl OidcConfig {
    /// Validates the OIDC configuration.
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration is invalid.
    pub fn validate(&self) -> Result<(), crate::Error> {
        if self.issuer_url.is_empty() {
            return Err(crate::Error::Configuration(
                "oidc.issuer_url is required".to_owned(),
            ));
        }
        if self.client_id.is_empty() {
            return Err(crate::Error::Configuration(
                "oidc.client_id is required".to_owned(),
            ));
        }
        if self.scopes.is_empty() {
            return Err(crate::Error::Configuration(
                "at least one OIDC scope is required".to_owned(),
            ));
        }
        if !self.code_challenge_method.eq_ignore_ascii_case("S256") {
            return Err(crate::Error::Configuration(
                "oidc.code_challenge_method must be S256".to_owned(),
            ));
        }
        if let Some(post_logout) = &self.post_logout_redirect_uri
            && !(post_logout.starts_with("https://") || post_logout.starts_with("http://"))
        {
            return Err(crate::Error::Configuration(
                "oidc.post_logout_redirect_uri must be an absolute http(s) URI".to_owned(),
            ));
        }
        Ok(())
    }
}
