//! Workspace management routes.
//!
//! Per T045: Workspace CRUD endpoints.

use axum::{
    Router,
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, patch, post},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use flora_core::error::{Error, Result};
use flora_core::models::{CreateWorkspaceInput, Permission, Role, UpdateWorkspaceInput, Workspace};
use flora_core::repositories::{PgMembershipRepository, PgRoleRepository, PgWorkspaceRepository};
use flora_core::rls::{TenantTx, begin_tenant};

use crate::extractors::AuthExtractor;

use super::AppState;

/// Query parameters for listing workspaces.
#[derive(Debug, Deserialize)]
pub struct ListWorkspacesQuery {
    /// Optional organization ID filter.
    pub organization_id: Option<Uuid>,
}

/// Request body for creating a workspace.
#[derive(Debug, Deserialize)]
pub struct CreateWorkspaceRequest {
    /// Workspace name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
}

/// Authorization rule shared by `POST /workspaces` and its unit tests.
fn can_create_workspace(role: &Role) -> bool {
    role.has_permission(Permission::WorkspaceWrite)
        || role.has_permission(Permission::WorkspaceAdmin)
}

/// Response body for a workspace.
#[derive(Debug, Serialize)]
pub struct WorkspaceResponse {
    /// Workspace ID.
    pub id: String,
    /// Organization ID.
    pub organization_id: String,
    /// Workspace name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// Creation timestamp.
    pub created_at: String,
    /// Last update timestamp.
    pub updated_at: String,
}

impl From<Workspace> for WorkspaceResponse {
    fn from(workspace: Workspace) -> Self {
        Self {
            id: workspace.id.to_string(),
            organization_id: workspace.organization_id.to_string(),
            name: workspace.name,
            description: workspace.description,
            created_at: workspace.created_at.to_rfc3339(),
            updated_at: workspace.updated_at.to_rfc3339(),
        }
    }
}

/// Response body for a workspace switch operation.
#[derive(Debug, Serialize)]
pub struct WorkspaceSwitchResponse {
    /// The workspace ID that was switched to.
    pub workspace_id: String,
    /// The organization ID of the workspace.
    pub organization_id: String,
    /// The workspace name.
    pub name: String,
    /// Message confirming the switch.
    pub message: String,
}

/// Reasserts the tenant GUC and commits, or rolls back on any handler error.
///
/// The handler's original error is preserved; a rollback failure is secondary.
async fn finish_tenant_tx<T>(mut tenant: TenantTx<'_>, outcome: Result<T>) -> Result<T> {
    match outcome {
        Ok(value) => {
            if let Err(err) = tenant.reassert().await {
                let _ = tenant.rollback().await;
                return Err(err);
            }
            tenant.commit().await?;
            Ok(value)
        }
        Err(err) => {
            let _ = tenant.rollback().await;
            Err(err)
        }
    }
}

/// Creates the workspace router.
pub fn create_workspace_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_workspaces))
        .route("/", post(create_workspace))
        .route("/{workspace_id}", get(get_workspace))
        .route("/{workspace_id}", patch(update_workspace))
        .route("/{workspace_id}", delete(delete_workspace))
        .route("/{workspace_id}/switch", post(switch_workspace))
}

/// `GET /api/v1/workspaces` — List workspaces in an organization.
async fn list_workspaces(
    State(state): State<AppState>,
    auth: AuthExtractor,
) -> Result<Json<Vec<WorkspaceResponse>>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        let _ = membership_repo
            .find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;

        let workspaces = workspace_repo
            .find_by_organization_id_in_tx(tenant.executor(), org_id)
            .await?;
        Ok(Json(
            workspaces
                .into_iter()
                .map(WorkspaceResponse::from)
                .collect(),
        ))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `POST /api/v1/workspaces` — Create a new workspace.
async fn create_workspace(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<CreateWorkspaceRequest>,
) -> Result<(StatusCode, Json<WorkspaceResponse>)> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let role_repo = PgRoleRepository::new((*state.db_pool).clone());
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        let membership = membership_repo
            .find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;

        let role = role_repo
            .find_by_id_and_organization_in_tx(tenant.executor(), membership.role_id, org_id)
            .await?
            .ok_or_else(|| Error::RoleNotFound(membership.role_id.to_string()))?;
        if !can_create_workspace(&role) {
            return Err(Error::Forbidden("Insufficient permissions".to_string()));
        }

        let input = CreateWorkspaceInput {
            name: req.name,
            description: req.description,
        };
        input.validate().map_err(Error::from)?;

        let workspace = Workspace::new(org_id, &input.name, input.description);
        workspace_repo
            .create_in_tx(tenant.executor(), &workspace)
            .await
    }
    .await;

    let created = finish_tenant_tx(tenant, outcome).await?;
    tracing::info!(workspace_id = %created.id, org_id = %org_id, user_id = %user_id, "Workspace created");
    Ok((StatusCode::CREATED, Json(WorkspaceResponse::from(created))))
}

/// `GET /api/v1/workspaces/{workspace_id}` — Get a workspace by ID.
async fn get_workspace(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(workspace_id): Path<Uuid>,
) -> Result<Json<WorkspaceResponse>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        // Verify user is a member of the organization
        let _ = membership_repo
            .find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;

        // Verify workspace belongs to this organization
        let workspace = workspace_repo
            .find_by_id_in_tx(tenant.executor(), workspace_id)
            .await?
            .ok_or_else(|| Error::WorkspaceNotFound(workspace_id.to_string()))?;

        if workspace.organization_id != org_id {
            return Err(Error::Forbidden(
                "Workspace belongs to a different organization".to_string(),
            ));
        }

        Ok(Json(WorkspaceResponse::from(workspace)))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `PATCH /api/v1/workspaces/{workspace_id}` — Update a workspace.
async fn update_workspace(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(workspace_id): Path<Uuid>,
    Json(req): Json<UpdateWorkspaceInput>,
) -> Result<Json<WorkspaceResponse>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let role_repo = PgRoleRepository::new((*state.db_pool).clone());
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        // Verify workspace belongs to this organization
        let existing = workspace_repo
            .find_by_id_in_tx(tenant.executor(), workspace_id)
            .await?
            .ok_or_else(|| Error::WorkspaceNotFound(workspace_id.to_string()))?;
        if existing.organization_id != org_id {
            return Err(Error::Forbidden(
                "Workspace belongs to a different organization".to_string(),
            ));
        }

        // Verify user has permission to update workspaces in this org
        let membership = membership_repo
            .find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;

        // Check if user has workspace:write or workspace:admin permission
        let role = role_repo
            .find_by_id_and_organization_in_tx(tenant.executor(), membership.role_id, org_id)
            .await?
            .ok_or_else(|| Error::RoleNotFound(membership.role_id.to_string()))?;
        if !role.has_permission(Permission::WorkspaceWrite)
            && !role.has_permission(Permission::WorkspaceAdmin)
        {
            return Err(Error::Forbidden("Insufficient permissions".to_string()));
        }

        req.validate().map_err(Error::from)?;

        let workspace = Workspace {
            id: existing.id,
            organization_id: existing.organization_id,
            name: req.name.unwrap_or(existing.name),
            description: req.description.or(existing.description),
            created_at: existing.created_at,
            updated_at: chrono::Utc::now(),
        };

        workspace_repo
            .update_in_tx(tenant.executor(), workspace_id, &workspace)
            .await
    }
    .await;

    let updated = finish_tenant_tx(tenant, outcome).await?;
    tracing::info!(workspace_id = %updated.id, org_id = %org_id, user_id = %user_id, "Workspace updated");
    Ok(Json(WorkspaceResponse::from(updated)))
}

/// `DELETE /api/v1/workspaces/{workspace_id}` — Delete a workspace.
async fn delete_workspace(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(workspace_id): Path<Uuid>,
) -> Result<StatusCode> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let role_repo = PgRoleRepository::new((*state.db_pool).clone());
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        // Verify workspace belongs to this organization
        let existing = workspace_repo
            .find_by_id_in_tx(tenant.executor(), workspace_id)
            .await?
            .ok_or_else(|| Error::WorkspaceNotFound(workspace_id.to_string()))?;
        if existing.organization_id != org_id {
            return Err(Error::Forbidden(
                "Workspace belongs to a different organization".to_string(),
            ));
        }

        // Verify user has permission to delete workspaces in this org
        let membership = membership_repo
            .find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;

        // Check if user has workspace:admin permission
        let role = role_repo
            .find_by_id_and_organization_in_tx(tenant.executor(), membership.role_id, org_id)
            .await?
            .ok_or_else(|| Error::RoleNotFound(membership.role_id.to_string()))?;
        if !role.has_permission(Permission::WorkspaceAdmin) {
            return Err(Error::Forbidden("Insufficient permissions".to_string()));
        }

        workspace_repo
            .delete_in_tx(tenant.executor(), workspace_id)
            .await
    }
    .await;

    finish_tenant_tx(tenant, outcome).await?;
    tracing::info!(workspace_id = %workspace_id, org_id = %org_id, user_id = %user_id, "Workspace deleted");
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/workspaces/{workspace_id}/switch` — Switch the current workspace context.
///
/// Verifies the workspace belongs to the user's current organization and
/// returns the workspace context for subsequent requests.
async fn switch_workspace(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(workspace_id): Path<Uuid>,
) -> Result<Json<WorkspaceSwitchResponse>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        // Verify user is a member of the organization
        let _ = membership_repo
            .find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;

        // Fetch workspace and verify it belongs to the user's organization
        let workspace = workspace_repo
            .find_by_id_in_tx(tenant.executor(), workspace_id)
            .await?
            .ok_or_else(|| Error::WorkspaceNotFound(workspace_id.to_string()))?;

        if workspace.organization_id != org_id {
            return Err(Error::Forbidden(
                "Workspace belongs to a different organization".to_string(),
            ));
        }

        Ok(workspace)
    }
    .await;

    let workspace = finish_tenant_tx(tenant, outcome).await?;

    tracing::info!(
        workspace_id = %workspace_id,
        workspace_name = %workspace.name,
        org_id = %org_id,
        user_id = %user_id,
        "Workspace switched"
    );

    Ok(Json(WorkspaceSwitchResponse {
        workspace_id: workspace.id.to_string(),
        organization_id: workspace.organization_id.to_string(),
        name: workspace.name,
        message: "Workspace context switched successfully".to_string(),
    }))
}

#[cfg(test)]
mod tests {
    use flora_core::models::Role;
    use uuid::Uuid;

    use super::can_create_workspace;

    fn role_with(permissions: &[&str]) -> Role {
        let mut role = Role::new(Uuid::now_v7(), "test-role");
        role.permissions = serde_json::json!(permissions);
        role
    }

    #[test]
    fn test_allows_wildcard_admin_and_explicit_write() {
        assert!(can_create_workspace(&role_with(&["*"])));
        assert!(can_create_workspace(&role_with(&["workspace:write"])));
        assert!(can_create_workspace(&role_with(&["workspace:admin"])));
        assert!(can_create_workspace(&role_with(&["WorkspaceWrite"])));
    }

    #[test]
    fn test_denies_empty_and_unrelated_permissions() {
        assert!(!can_create_workspace(&role_with(&[])));
        assert!(!can_create_workspace(&role_with(&[
            "workspace:read",
            "task:write"
        ])));
        assert!(!can_create_workspace(&role_with(&["WorkspaceRead"])));
    }
}
