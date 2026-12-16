//! OIDC / Zitadel configuration.

use serde::{Deserialize, Serialize};

/// Configuration for OIDC / Zitadel authentication.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OidcConfig {
    /// Zitadel issuer URL (e.g., <https://zitadel.example.com>).
    pub issuer_url: String,
    /// Zitadel client ID.
    #[serde(deserialize_with = "de_string")]
    pub client_id: String,
    /// Zitadel client secret.
    #[serde(deserialize_with = "de_string")]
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
    /// Name of the ID-token claim carrying the provider organization id used
    /// to resolve the Flora tenant at login (`FLORA_OIDC__IDP_ORG_CLAIM`).
    /// Unset disables tenant pre-resolution: sessions start organization-less
    /// and the client selects an organization afterwards.
    #[serde(default)]
    pub idp_org_claim: Option<String>,
    /// Whether the local Argon2id password endpoint stays mounted.
    ///
    /// `true` for Seed/bootstrap/recovery. Set `false` when an external OP is
    /// authoritative: the local path bypasses the OP's MFA/passkey policy.
    #[serde(default = "default_local_password_login_enabled")]
    pub local_password_login_enabled: bool,
}

/// Deserializes a config string that may arrive as a bare number or boolean.
///
/// Figment parses unquoted environment values as TOML scalars, so an
/// all-digit value (Zitadel client IDs are numeric) arrives as an unsigned
/// integer and fails `String` deserialization at startup. Accept any scalar
/// and stringify it; composite values remain an error.
fn de_string<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    match value {
        serde_json::Value::String(s) => Ok(s),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        serde_json::Value::Bool(b) => Ok(b.to_string()),
        _ => Err(serde::de::Error::custom(
            "expected a string-compatible scalar value",
        )),
    }
}

const fn default_local_password_login_enabled() -> bool {
    true
}

/// Typed `IdTokenClaims` field names (flora-api) that a flattened extra claim
/// can never shadow. Configuring one as the organization claim would silently
/// disable tenant resolution, so startup rejects it instead (spec 211).
const RESERVED_IDP_ORG_CLAIM_NAMES: &[&str] = &[
    "sub",
    "iss",
    "aud",
    "exp",
    "nonce",
    "email",
    "email_verified",
    "name",
];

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
            idp_org_claim: None,
            local_password_login_enabled: true,
        }
    }
}

impl OidcConfig {
    /// Configured identity-provider organization claim name, trimmed; `None` when disabled.
    #[must_use]
    pub fn idp_org_claim_name(&self) -> Option<&str> {
        self.idp_org_claim
            .as_deref()
            .map(str::trim)
            .filter(|claim| !claim.is_empty())
    }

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
        if let Some(claim) = &self.idp_org_claim
            && claim.trim().is_empty()
        {
            return Err(crate::Error::Configuration(
                "oidc.idp_org_claim must not be blank when set".to_owned(),
            ));
        }
        if let Some(claim) = self.idp_org_claim_name()
            && RESERVED_IDP_ORG_CLAIM_NAMES.contains(&claim)
        {
            return Err(crate::Error::Configuration(
                "oidc.idp_org_claim must not name a reserved ID-token field (sub/iss/aud/exp/nonce/email/email_verified/name)".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_with_claim(claim: Option<&str>) -> OidcConfig {
        OidcConfig {
            idp_org_claim: claim.map(str::to_owned),
            ..OidcConfig::default()
        }
    }

    #[test]
    fn validate_rejects_blank_idp_org_claim() {
        assert!(config_with_claim(Some("  ")).validate().is_err());
    }

    #[test]
    fn validate_rejects_reserved_idp_org_claim_names() {
        for reserved in RESERVED_IDP_ORG_CLAIM_NAMES {
            assert!(
                config_with_claim(Some(reserved)).validate().is_err(),
                "{reserved} must be rejected"
            );
        }
    }

    #[test]
    fn validate_accepts_ordinary_idp_org_claim() {
        assert!(config_with_claim(Some("flora_org")).validate().is_ok());
        assert!(config_with_claim(None).validate().is_ok());
    }

    #[test]
    fn oidc_credentials_accept_bare_numeric_env_values() {
        // Zitadel client IDs are all-digit; Figment delivers them as numbers.
        let parsed: Result<OidcConfig, _> = serde_json::from_value(serde_json::json!({
            "issuer_url": "https://issuer.example.test",
            "client_id": 123_456_789u64,
            "client_secret": 987_654_321u64,
            "scopes": ["openid", "profile", "email"],
            "code_challenge_method": "S256",
            "allowed_redirect_uris": [],
            "post_logout_redirect_uri": null,
            "idp_org_claim": null,
            "local_password_login_enabled": true,
        }));
        assert!(parsed.is_ok());
        if let Ok(config) = parsed {
            assert_eq!(config.client_id, "123456789");
            assert_eq!(config.client_secret, "987654321");
        }
    }

    #[test]
    fn oidc_credentials_keep_string_values_verbatim() {
        let parsed: Result<OidcConfig, _> = serde_json::from_value(serde_json::json!({
            "issuer_url": "https://issuer.example.test",
            "client_id": "flora-client",
            "client_secret": "s3cr3t-value",
            "scopes": ["openid", "profile", "email"],
            "code_challenge_method": "S256",
            "allowed_redirect_uris": [],
            "post_logout_redirect_uri": null,
            "idp_org_claim": null,
            "local_password_login_enabled": true,
        }));
        assert!(parsed.is_ok());
        if let Ok(config) = parsed {
            assert_eq!(config.client_id, "flora-client");
            assert_eq!(config.client_secret, "s3cr3t-value");
        }
    }
}
