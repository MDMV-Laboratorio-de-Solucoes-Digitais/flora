//! Organization model — the top-level tenant.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

/// An organization is the top-level tenant in Flora.
///
/// Every resource belongs to exactly one organization, enforced by `organization_id`.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Organization {
    /// Unique identifier.
    pub id: Uuid,
    /// Display name of the organization.
    pub name: String,
    /// URL-safe slug, unique across the system.
    pub slug: String,
    /// JSONB settings: `retention_days`, `file_upload_limit_mb`, etc.
    pub settings: serde_json::Value,
    /// Organization id in the external identity provider (Zitadel org).
    ///
    /// This is a *selector* used to resolve the `IdP` organization to the Flora
    /// tenant; it is never the tenant proof (the verified DB session is).
    /// `NULL` for tenants that only use the local/bootstrap identity path.
    pub idp_org_id: Option<String>,
    /// When the organization was created.
    pub created_at: DateTime<Utc>,
    /// When the organization was last updated.
    pub updated_at: DateTime<Utc>,
}

impl Organization {
    /// Creates a new organization with a generated UUID.
    #[must_use]
    pub fn new(name: &str, slug: &str) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            name: name.to_owned(),
            slug: slug.to_lowercase(),
            settings: serde_json::json!({
                "file_upload_limit_mb": 100,
                "retention_days": 90,
                "org_quota_bytes": 10u64 * 1024 * 1024 * 1024,
                "workspace_quota_bytes": 2u64 * 1024 * 1024 * 1024,
            }),
            idp_org_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Binds the external `IdP` organization id to this tenant.
    #[must_use]
    pub fn with_idp_org_id(mut self, idp_org_id: &str) -> Self {
        self.idp_org_id = Some(idp_org_id.to_owned());
        self
    }

    /// Gets a setting value by key.
    #[must_use]
    pub fn setting<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_value(serde_json::json!(&self.settings[key])).ok()
    }
}

/// Input for creating an organization.
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateOrganizationInput {
    #[validate(length(min = 1, max = 255, message = "name must be 1-255 characters"))]
    /// Organization name.
    pub name: String,
    #[validate(length(min = 1, max = 63))]
    /// URL-safe slug (unique).
    pub slug: String,
    /// Optional custom settings.
    pub settings: Option<serde_json::Value>,
}

/// Input for updating an organization.
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateOrganizationInput {
    #[validate(length(min = 1, max = 255))]
    /// Updated organization name.
    pub name: Option<String>,
    /// Updated settings.
    pub settings: Option<serde_json::Value>,
}
