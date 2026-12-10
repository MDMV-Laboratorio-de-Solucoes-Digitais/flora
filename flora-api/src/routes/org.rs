//! Organization management routes.
//!
//! Per T024: Organization CRUD with RBAC.

use axum::{
    Router,
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use flora_core::error::{Error, Result};
use flora_core::models::{Membership, Organization, Role};
use flora_core::repositories::{
    PgMembershipRepository, PgOrganizationRepository, PgRoleRepository,
};
use flora_core::rls::{TenantTx, begin_tenant};
use flora_core::traits::MembershipRepository;

use crate::extractors::AuthExtractor;

use super::AppState;

/// Request body for creating an organization.
#[derive(Debug, Deserialize)]
pub struct CreateOrgRequest {
    /// The organization name.
    pub name: String,
    /// The organization slug (URL-friendly identifier).
    pub slug: String,
    /// Optional settings for the organization.
    pub settings: Option<serde_json::Value>,
}

/// Response body for an organization.
#[derive(Debug, Serialize)]
pub struct OrgResponse {
    /// The organization ID.
    pub id: String,
    /// The organization name.
    pub name: String,
    /// The organization slug.
    pub slug: String,
    /// The organization settings.
    pub settings: serde_json::Value,
    /// The creation timestamp.
    pub created_at: String,
}

impl From<Organization> for OrgResponse {
    fn from(org: Organization) -> Self {
        Self {
            id: org.id.to_string(),
            name: org.name,
            slug: org.slug,
            settings: org.settings,
            created_at: org.created_at.to_rfc3339(),
        }
    }
}

/// Response body for listing organizations the user belongs to.
#[derive(Debug, Serialize)]
pub struct OrgListItem {
    /// The organization ID.
    pub id: String,
    /// The organization name.
    pub name: String,
    /// The organization slug.
    pub slug: String,
    /// The user's role in the organization.
    pub role: String,
    /// The organization settings.
    pub settings: serde_json::Value,
}

/// Creates the organization management router.
pub fn create_org_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_user_orgs))
        .route("/", post(create_org))
        .route("/{id}", get(get_org))
}

async fn finish_tenant_tx<T>(mut tx: TenantTx<'_>, outcome: Result<T>) -> Result<T> {
    match outcome {
        Ok(value) => {
            tx.reassert().await?;
            tx.commit().await?;
            Ok(value)
        }
        Err(err) => {
            let _ = tx.rollback().await;
            Err(err)
        }
    }
}

/// `GET /api/orgs` — List organizations the authenticated user belongs to.
async fn list_user_orgs(
    State(state): State<AppState>,
    auth: AuthExtractor,
) -> Result<Json<Vec<OrgListItem>>> {
    let user_id = auth.user_id;

    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
    let role_repo = PgRoleRepository::new((*state.db_pool).clone());

    // Pre-org discovery (session has Uuid::nil() prior to select-organization per ADR-0005).
    let memberships = membership_repo.find_by_user_id(user_id).await?;

    let mut orgs = Vec::new();
    for membership in memberships {
        if membership.organization_id.is_nil() {
            continue;
        }
        let mut tx = begin_tenant(&state.db_pool, membership.organization_id).await?;
        let outcome = async {
            let Some(org) = org_repo
                .find_by_id_in_tx(tx.executor(), membership.organization_id)
                .await?
            else {
                return Ok(None);
            };
            let role_name = role_repo
                .find_by_id_and_organization_in_tx(
                    tx.executor(),
                    membership.role_id,
                    membership.organization_id,
                )
                .await?
                .map_or_else(|| "Member".to_string(), |r| r.name);
            Ok(Some(OrgListItem {
                id: org.id.to_string(),
                name: org.name,
                slug: org.slug,
                role: role_name,
                settings: org.settings,
            }))
        }
        .await;
        if let Some(item) = finish_tenant_tx(tx, outcome).await? {
            orgs.push(item);
        }
    }

    Ok(Json(orgs))
}

/// `POST /api/orgs` — Create a new organization.
///
/// The authenticated user is automatically added as the owner.
async fn create_org(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<CreateOrgRequest>,
) -> Result<(StatusCode, Json<OrgResponse>)> {
    let user_id = auth.user_id;
    let mut org = Organization::new(&req.name, &req.slug);
    if let Some(settings) = req.settings {
        org.settings = settings;
    }

    let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
    let role_repo = PgRoleRepository::new((*state.db_pool).clone());
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());

    let mut tx = begin_tenant(&state.db_pool, org.id).await?;
    let outcome = async {
        let created_org = org_repo.create_in_tx(tx.executor(), org).await?;

        let owner_role = Role {
            id: Uuid::now_v7(),
            organization_id: created_org.id,
            name: "Owner".to_string(),
            permissions: serde_json::json!(["*"]),
            description: Some("Full access to all resources".to_string()),
            is_builtin: true,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        let _created_role = role_repo
            .create_in_tx(tx.executor(), owner_role.clone())
            .await?;

        let member_role = Role {
            id: Uuid::now_v7(),
            organization_id: created_org.id,
            name: "Member".to_string(),
            // Canonical kebab-case permission strings: `has_permission()` compares
            // against `Permission::to_string()`, so legacy ["read","write"] silently
            // granted nothing (runtime-created orgs could not update their workspace).
            permissions: serde_json::json!([
                "workspace:read",
                "workspace:write",
                "channel:read",
                "channel:write",
                "message:read",
                "message:write",
                "task:read",
                "task:write",
                "task:assign",
                "file:read",
                "file:write",
                "notification:read"
            ]),
            description: Some("Read and write access to resources".to_string()),
            is_builtin: true,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        let _created_member_role = role_repo.create_in_tx(tx.executor(), member_role).await?;

        let membership = Membership {
            user_id,
            organization_id: created_org.id,
            role_id: owner_role.id,
            joined_at: chrono::Utc::now(),
            metadata: serde_json::json!({}),
        };
        let _created_membership = membership_repo
            .create_in_tx(tx.executor(), membership)
            .await?;

        Ok(created_org)
    }
    .await;
    let created_org = finish_tenant_tx(tx, outcome).await?;

    tracing::info!(org_id = %created_org.id, user_id = %user_id, "Organization created");
    Ok((StatusCode::CREATED, Json(OrgResponse::from(created_org))))
}

/// `GET /api/orgs/{id}` — Get a specific organization.
async fn get_org(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(org_id): Path<Uuid>,
) -> Result<Json<OrgResponse>> {
    // The path id is a selector, never proof: the verified session must be a
    // member of it before it can become a tenant GUC.
    let session_org = auth
        .require_member_org(&state)
        .await
        .map_err(|(status, message)| match status {
            StatusCode::BAD_REQUEST => Error::Validation {
                field: "organization_id".to_string(),
                message,
            },
            StatusCode::FORBIDDEN => Error::Forbidden(message),
            _ => Error::ServiceUnavailable("Authentication service unavailable".to_string()),
        })?;
    if org_id.is_nil() || org_id != session_org {
        return Err(Error::Forbidden(
            "You are not a member of this organization".to_string(),
        ));
    }
    let user_id = auth.user_id;
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());

    let mut tx = begin_tenant(&state.db_pool, session_org).await?;
    let outcome = async {
        let membership = membership_repo
            .find_by_user_and_organization_in_tx(tx.executor(), user_id, org_id)
            .await?;
        if membership.is_none() {
            return Err(Error::Forbidden(
                "You are not a member of this organization".to_string(),
            ));
        }

        org_repo
            .find_by_id_in_tx(tx.executor(), org_id)
            .await?
            .ok_or_else(|| Error::OrganizationNotFound(org_id.to_string()))
    }
    .await;
    let org = finish_tenant_tx(tx, outcome).await?;

    Ok(Json(OrgResponse::from(org)))
}
