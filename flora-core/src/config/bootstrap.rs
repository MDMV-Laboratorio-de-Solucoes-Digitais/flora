//! Startup bootstrap configuration for the local admin password.
//!
//! `FLORA_BOOTSTRAP__ADMIN_EMAIL` and `FLORA_BOOTSTRAP__ADMIN_PASSWORD` are
//! temporary recovery credentials: when both are set, they overwrite the
//! configured administrator's password hash on EVERY startup, even if a hash
//! already exists. Remove both variables after the password has been recovered.
//!
//! Setting `FLORA_BOOTSTRAP__ADMIN_EMAIL` to exactly `*` is an explicit,
//! temporary recovery opt-in: it targets the first active user
//! (`ORDER BY created_at ASC, id ASC LIMIT 1`) when the address is unknown.
//! The wildcard selector expires on 2026-11-29 (ADR-0007); after that date it
//! is rejected in configuration validation and never activates a lookup.

use std::fmt;

use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::error::{Error, Result};
use crate::repositories::PgUserRepository;
use crate::services::PasswordService;
use crate::traits::UserRepository;

/// Last UTC date on which the `*` wildcard recovery selector is valid
/// (ADR-0007: expires 2026-11-29T23:59:59Z).
const WILDCARD_LAST_VALID_DATE: NaiveDate = match NaiveDate::from_ymd_opt(2026, 11, 29) {
    Some(date) => date,
    None => NaiveDate::MAX,
};

/// Optional startup credentials for an already-bootstrapped administrator.
#[derive(Clone, Default, Deserialize, Serialize)]
pub struct BootstrapConfig {
    /// E-mail of the existing administrator account.
    #[serde(default)]
    pub admin_email: Option<String>,
    /// Temporary recovery password; never serialized or logged.
    #[serde(default, skip_serializing)]
    pub admin_password: Option<String>,
}

impl fmt::Debug for BootstrapConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BootstrapConfig")
            .field("admin_email", &self.admin_email)
            .field(
                "admin_password",
                &self.admin_password.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

impl BootstrapConfig {
    /// Whether both startup credentials were provided.
    #[must_use]
    pub const fn is_configured(&self) -> bool {
        self.admin_email.is_some() && self.admin_password.is_some()
    }

    /// Whether the selector is exactly `*` after trimming.
    ///
    /// Public so the API can gate the temporary `*` login selector on the
    /// same opt-in used by startup password recovery. This is purely
    /// syntactic: use [`Self::wildcard_active`] for the expiry-aware check.
    #[must_use]
    pub fn is_wildcard_selector(&self) -> bool {
        self.admin_email
            .as_deref()
            .is_some_and(|email| email.trim() == "*")
    }

    /// Whether the wildcard selector is present and still within its
    /// ADR-0007 validity window (through 2026-11-29, UTC).
    #[must_use]
    pub fn wildcard_active(&self) -> bool {
        self.wildcard_active_on(Utc::now().date_naive())
    }

    fn wildcard_active_on(&self, today: NaiveDate) -> bool {
        self.is_wildcard_selector() && today <= WILDCARD_LAST_VALID_DATE
    }

    /// Validates the startup credentials without revealing their values.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for incomplete credentials, an invalid
    /// e-mail/selector (only an exact address or `*` is accepted), an expired
    /// wildcard selector, or a password outside 15..1024 characters.
    pub fn validate(&self) -> Result<()> {
        self.validate_on(Utc::now().date_naive())
    }

    fn validate_on(&self, today: NaiveDate) -> Result<()> {
        match (self.admin_email.as_deref(), self.admin_password.as_deref()) {
            (None, None) => Ok(()),
            (Some(_), None) => Err(Error::Configuration(
                "FLORA_BOOTSTRAP__ADMIN_PASSWORD is required when ADMIN_EMAIL is set".to_owned(),
            )),
            (None, Some(_)) => Err(Error::Configuration(
                "FLORA_BOOTSTRAP__ADMIN_EMAIL is required when ADMIN_PASSWORD is set".to_owned(),
            )),
            (Some(email), Some(password)) => {
                let email = email.trim();
                let valid = self.is_wildcard_selector()
                    || (email.len() <= 255
                        && !email.chars().any(char::is_whitespace)
                        && email.split_once('@').is_some_and(|(local, domain)| {
                            !local.is_empty() && !domain.is_empty() && domain.contains('.')
                        }));
                if !valid {
                    return Err(Error::Configuration(
                        "FLORA_BOOTSTRAP__ADMIN_EMAIL must be a valid e-mail address or '*'"
                            .to_owned(),
                    ));
                }
                if self.is_wildcard_selector() && !self.wildcard_active_on(today) {
                    return Err(Error::Configuration(
                        "FLORA_BOOTSTRAP__ADMIN_EMAIL='*' expired on 2026-11-29 (ADR-0007); remove the bootstrap variables and use an exact administrator e-mail"
                            .to_owned(),
                    ));
                }
                PasswordService::validate_password(password, "admin_password")
            }
        }
    }
}

/// Overwrites the configured administrator's password hash on every startup.
///
/// Both recovery variables must be present. `ADMIN_EMAIL` is either an exact
/// address or `*` (explicit temporary opt-in targeting the first active user).
/// The password is validated before any database write, and neither the
/// password nor the resulting hash is logged.
///
/// Returns `true` when the hash was written, `false` when recovery was not
/// configured or the e-mail matched no user.
///
/// # Errors
///
/// Returns an error for invalid configuration or database failure.
pub async fn apply_startup_password(
    pool: &PgPool,
    config: &BootstrapConfig,
    password_service: &PasswordService,
) -> Result<bool> {
    config.validate()?;
    let (Some(email), Some(password)) = (
        config.admin_email.as_deref(),
        config.admin_password.as_deref(),
    ) else {
        return Ok(false);
    };
    let email = email.trim().to_lowercase();

    let repo = PgUserRepository::new(pool.clone());
    // `*` é um opt-in temporário: apenas administradores built-in, e nunca
    // reaplicado após o consumo do marcador one-shot.
    let user = if config.is_wildcard_selector() {
        if crate::services::wildcard_consumed(pool).await? {
            tracing::warn!("wildcard recovery opt-in already consumed; startup password skipped");
            return Ok(false);
        }
        crate::services::find_wildcard_admin(pool).await?
    } else {
        repo.find_by_email(&email).await?
    };
    let Some(user) = user else {
        if config.is_wildcard_selector() {
            tracing::warn!(
                "FLORA_BOOTSTRAP__ADMIN_EMAIL='*' matched no active user; startup password skipped"
            );
        } else {
            tracing::warn!(
                "FLORA_BOOTSTRAP__ADMIN_EMAIL does not match an existing user; startup password skipped"
            );
        }
        return Ok(false);
    };
    // Recovery must replace an existing hash as well; the conditional repository
    // helper would silently skip exactly the accounts that need recovery.
    let hash = password_service.hash(password)?;
    // Unconditional replacement via SECURITY DEFINER (spec 221): a
    // pool-direct UPDATE would silently affect zero rows under FORCE RLS
    // once the pool flips to flora_app, disabling password recovery.
    let applied: bool =
        sqlx::query_scalar("SELECT flora_replace_password_hash_unconditional($1, $2, $3)")
            .bind(user.id)
            .bind(&hash)
            .bind(Utc::now())
            .fetch_one(pool)
            .await
            .map_err(Error::from_sqlx)?;
    if applied {
        tracing::info!(user_id = %user.id, "Startup administrator password overwritten");
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::{BootstrapConfig, NaiveDate};

    #[test]
    fn empty_configuration_is_valid() {
        assert!(BootstrapConfig::default().validate().is_ok());
        assert!(!BootstrapConfig::default().is_configured());
    }

    #[test]
    fn partial_configuration_is_rejected() {
        let config = BootstrapConfig {
            admin_email: Some("admin@example.test".to_owned()),
            ..BootstrapConfig::default()
        };
        assert!(config.validate().is_err());
        let config = BootstrapConfig {
            admin_password: Some("SenhaForte@12345".to_owned()),
            ..BootstrapConfig::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn valid_configuration_is_accepted() {
        let config = BootstrapConfig {
            admin_email: Some("admin@example.test".to_owned()),
            admin_password: Some("SenhaForte@12345".to_owned()),
        };
        assert!(config.is_configured());
        assert!(config.validate().is_ok());
        assert!(!format!("{config:?}").contains("SenhaForte@12345"));
    }

    fn valid_date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap_or_default()
    }

    #[test]
    fn wildcard_selector_is_accepted_and_redacts_password() {
        let config = BootstrapConfig {
            admin_email: Some("*".to_owned()),
            admin_password: Some("SenhaForte@12345".to_owned()),
        };
        assert!(config.is_configured());
        assert!(config.validate_on(valid_date(2026, 11, 29)).is_ok());
        assert!(!format!("{config:?}").contains("SenhaForte@12345"));
    }

    #[test]
    fn wildcard_selector_is_rejected_after_adr_expiry() {
        for selector in ["*", "  *  "] {
            let config = BootstrapConfig {
                admin_email: Some(selector.to_owned()),
                admin_password: Some("SenhaForte@12345".to_owned()),
            };
            assert!(
                config.validate_on(valid_date(2026, 11, 30)).is_err(),
                "{selector:?} must be rejected after 2026-11-29"
            );
            assert!(!config.wildcard_active_on(valid_date(2026, 11, 30)));
            assert!(config.wildcard_active_on(valid_date(2026, 11, 29)));
        }
    }

    #[test]
    fn exact_email_recovery_remains_valid_after_adr_expiry() {
        let config = BootstrapConfig {
            admin_email: Some("admin@example.test".to_owned()),
            admin_password: Some("SenhaForte@12345".to_owned()),
        };
        assert!(config.validate_on(valid_date(2026, 11, 30)).is_ok());
        assert!(!config.wildcard_active_on(valid_date(2026, 11, 30)));
    }

    #[test]
    fn only_exact_wildcard_token_activates_selection() {
        let wildcard = BootstrapConfig {
            admin_email: Some("  *  ".to_owned()),
            admin_password: Some("SenhaForte@12345".to_owned()),
        };
        assert!(wildcard.is_wildcard_selector());

        for selector in [
            "*@x.com",
            "foo*",
            "**",
            "admin@example.test",
            "*admin@example.test",
        ] {
            let config = BootstrapConfig {
                admin_email: Some(selector.to_owned()),
                admin_password: Some("SenhaForte@12345".to_owned()),
            };
            assert!(
                !config.is_wildcard_selector(),
                "{selector} must not activate the wildcard selector"
            );
        }

        // Typo-like tokens are rejected by validation: no exact lookup, no fallback.
        let typo = BootstrapConfig {
            admin_email: Some("foo*".to_owned()),
            admin_password: Some("SenhaForte@12345".to_owned()),
        };
        assert!(typo.validate().is_err());
    }

    #[test]
    fn invalid_password_is_rejected_before_any_write() {
        let config = BootstrapConfig {
            admin_email: Some("*".to_owned()),
            admin_password: Some("curta".to_owned()),
        };
        assert!(config.validate_on(valid_date(2026, 11, 29)).is_err());
    }

    #[expect(
        clippy::expect_used,
        reason = "serializing this plain config is infallible in this unit test"
    )]
    #[test]
    fn serialized_config_never_contains_password() {
        let config = BootstrapConfig {
            admin_email: Some("*".to_owned()),
            admin_password: Some("SenhaForte@12345".to_owned()),
        };
        let serialized = serde_json::to_string(&config).expect("serialization must succeed");
        assert!(!serialized.contains("SenhaForte@12345"));
    }
}

#[cfg(test)]
mod proptests {
    use proptest::prelude::*;

    use super::BootstrapConfig;

    proptest! {
        #[test]
        fn wildcard_selector_matches_trimmed_exact_token(
            email in prop_oneof![
                Just("*".to_owned()),
                Just("  * \t".to_owned()),
                any::<String>()
            ],
        ) {
            let config = BootstrapConfig {
                admin_email: Some(email.clone()),
                admin_password: None,
            };
            prop_assert_eq!(
                config.is_wildcard_selector(),
                email.trim() == "*"
            );
        }
    }
}
