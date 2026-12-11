//! Workspace management routes.
//!
//! Per T045: Workspace CRUD endpoints.

use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{Json, Response},
    routing::{delete, get, patch, post},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use flora_core::error::{Error, Result};
use flora_core::models::{
    CreateWorkspaceInput, Pagination, Permission, Role, UpdateWorkspaceInput, Workspace,
};
use flora_core::repositories::{
    PgChannelRepository, PgFileRepository, PgMembershipRepository, PgMessageRepository,
    PgNoteRepository, PgRoleRepository, PgTaskRepository, PgWorkspaceRepository,
};
use flora_core::rls::{TenantTx, begin_tenant};
use flora_core::traits::FileRepository;

use crate::extractors::AuthExtractor;
use crate::tenant::ensure_workspace_in_org_in_tx;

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
        .route("/{workspace_id}/export", get(export_workspace))
}

/// One member row in a workspace export (ids only; no contact PII).
#[derive(Debug, Serialize)]
struct ExportMember {
    /// User ID.
    user_id: String,
    /// Organization role ID.
    role_id: String,
    /// Membership creation timestamp (RFC3339).
    joined_at: String,
}

/// One task row in a workspace export.
#[derive(Debug, Serialize)]
struct ExportTask {
    /// Task ID.
    id: String,
    /// Task title.
    title: String,
    /// Task description.
    description: Option<String>,
    /// Task status.
    status: String,
    /// Creator user ID.
    creator_id: String,
    /// Assignee user ID, when assigned.
    assignee_id: Option<String>,
    /// Creation timestamp (RFC3339).
    created_at: String,
    /// Last update timestamp (RFC3339).
    updated_at: String,
}

/// One note row in a workspace export.
#[derive(Debug, Serialize)]
struct ExportNote {
    /// Note ID.
    id: String,
    /// Note title.
    title: String,
    /// Markdown content.
    content: String,
    /// Author user ID.
    author_id: String,
    /// Creation timestamp (RFC3339).
    created_at: String,
    /// Last update timestamp (RFC3339).
    updated_at: String,
}

/// One message row in a workspace export.
#[derive(Debug, Serialize)]
struct ExportMessage {
    /// Message ID.
    id: String,
    /// Sender user ID.
    sender_id: String,
    /// Text content.
    content: String,
    /// Parent message ID for thread replies.
    thread_id: Option<String>,
    /// Whether the message was edited.
    is_edited: bool,
    /// Creation timestamp (RFC3339).
    created_at: String,
    /// Last update timestamp (RFC3339).
    updated_at: String,
}

/// One channel with its messages in a workspace export.
#[derive(Debug, Serialize)]
struct ExportChannel {
    /// Channel ID.
    id: String,
    /// Channel name.
    name: String,
    /// Channel type (`public`/`private`).
    channel_type: String,
    /// Creation timestamp (RFC3339).
    created_at: String,
    /// Last update timestamp (RFC3339).
    updated_at: String,
    /// Channel messages in timeline order.
    messages: Vec<ExportMessage>,
}

/// One file metadata row in a workspace export (bytes excluded by design).
#[derive(Debug, Serialize)]
struct ExportFile {
    /// File ID.
    id: String,
    /// Original filename.
    name: String,
    /// MIME type.
    file_type: String,
    /// Size in bytes.
    size_bytes: i64,
    /// Uploader user ID.
    owner_id: String,
    /// SHA-256 checksum, when recorded.
    checksum: Option<String>,
    /// Creation timestamp (RFC3339).
    created_at: String,
    /// Last update timestamp (RFC3339).
    updated_at: String,
}

/// Full workspace export payload (portability / logical backup).
#[derive(Debug, Serialize)]
struct WorkspaceExport {
    /// Export generation timestamp (RFC3339).
    exported_at: String,
    /// Owning organization ID.
    organization_id: String,
    /// Workspace metadata.
    workspace: WorkspaceResponse,
    /// Organization members (ids and roles only).
    members: Vec<ExportMember>,
    /// Active tasks, oldest first.
    tasks: Vec<ExportTask>,
    /// Notes, oldest first.
    notes: Vec<ExportNote>,
    /// Channels with their messages, oldest first.
    channels: Vec<ExportChannel>,
    /// File metadata (bytes excluded), oldest first.
    files: Vec<ExportFile>,
}

/// Page size for the paginated export loops (matches `Pagination` cap).
const EXPORT_PAGE_SIZE: usize = 100;

/// Collects every message of one channel in timeline order (offset loop).
async fn collect_channel_messages(
    executor: &mut sqlx::PgConnection,
    channel_id: Uuid,
) -> Result<Vec<ExportMessage>> {
    let mut messages = Vec::new();
    let mut offset = 0usize;
    loop {
        let page = PgMessageRepository::find_by_channel_id_in_tx(
            executor,
            channel_id,
            Pagination {
                limit: EXPORT_PAGE_SIZE,
                offset,
            },
        )
        .await?;
        let count = page.items.len();
        messages.extend(page.items.into_iter().map(|m| ExportMessage {
            id: m.id.to_string(),
            sender_id: m.sender_id.to_string(),
            content: m.content,
            thread_id: m.thread_id.map(|id| id.to_string()),
            is_edited: m.is_edited,
            created_at: m.created_at.to_rfc3339(),
            updated_at: m.updated_at.to_rfc3339(),
        }));
        if count < EXPORT_PAGE_SIZE {
            break;
        }
        offset += count;
    }
    Ok(messages)
}

/// Collects every file metadata row of one workspace (offset loop).
async fn collect_workspace_files(
    file_repo: &PgFileRepository,
    executor: &mut sqlx::PgConnection,
    org_id: Uuid,
    workspace_id: Uuid,
) -> Result<Vec<ExportFile>> {
    let mut files = Vec::new();
    let mut offset = 0usize;
    loop {
        let page = file_repo
            .find_by_workspace_id_in_tx(
                executor,
                org_id,
                workspace_id,
                Pagination {
                    limit: EXPORT_PAGE_SIZE,
                    offset,
                },
            )
            .await?;
        let count = page.items.len();
        files.extend(page.items.into_iter().map(|f| ExportFile {
            id: f.id.to_string(),
            name: f.name,
            file_type: f.file_type,
            size_bytes: f.size_bytes,
            owner_id: f.owner_id.to_string(),
            checksum: f.checksum,
            created_at: f.created_at.to_rfc3339(),
            updated_at: f.updated_at.to_rfc3339(),
        }));
        if count < EXPORT_PAGE_SIZE {
            break;
        }
        offset += count;
    }
    Ok(files)
}

/// Collects channels with messages for one workspace inside the tenant tx.
async fn collect_workspace_channels(
    executor: &mut sqlx::PgConnection,
    workspace_id: Uuid,
) -> Result<Vec<ExportChannel>> {
    let mut channels = Vec::new();
    for channel in PgChannelRepository::find_by_workspace_id_in_tx(executor, workspace_id).await? {
        let messages = collect_channel_messages(executor, channel.id).await?;
        channels.push(ExportChannel {
            id: channel.id.to_string(),
            name: channel.name,
            channel_type: channel.channel_type.to_string(),
            created_at: channel.created_at.to_rfc3339(),
            updated_at: channel.updated_at.to_rfc3339(),
            messages,
        });
    }
    Ok(channels)
}

/// `GET /api/v1/workspaces/{workspace_id}/export` — Exports one workspace as JSON.
///
/// Membership-gated like the tasks CSV export (`export_tasks` precedent): the
/// caller must belong to the session organization; a workspace from another
/// organization fails closed as 422 via `ensure_workspace_in_org_in_tx`. The
/// whole read runs in one tenant transaction and loops until every section is
/// exhausted, so nothing is silently truncated. File bytes and DMs are
/// excluded by design (metadata only; DMs are not workspace-scoped).
async fn export_workspace(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(workspace_id): Path<Uuid>,
) -> Result<Response> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let user_id = auth.user_id;
    let pool = (*state.db_pool).clone();
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let membership_repo = PgMembershipRepository::new(pool.clone());
        let _ = membership_repo
            .find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, workspace_id).await?;
        let workspace = PgWorkspaceRepository::new(pool.clone())
            .find_by_id_in_tx(tenant.executor(), workspace_id)
            .await?
            .ok_or_else(|| Error::Validation {
                field: "workspace_id".to_string(),
                message: "workspace not found".to_string(),
            })?;

        let members = membership_repo
            .find_by_organization_id_in_tx(tenant.executor(), org_id)
            .await?
            .into_iter()
            .map(|m| ExportMember {
                user_id: m.user_id.to_string(),
                role_id: m.role_id.to_string(),
                joined_at: m.joined_at.to_rfc3339(),
            })
            .collect();

        let tasks =
            PgTaskRepository::list_all_for_export_in_tx(tenant.executor(), org_id, workspace_id)
                .await?
                .into_iter()
                .map(|t| ExportTask {
                    id: t.id.to_string(),
                    title: t.title,
                    description: t.description,
                    status: t.status.to_string(),
                    creator_id: t.creator_id.to_string(),
                    assignee_id: t.assignee_id.map(|id| id.to_string()),
                    created_at: t.created_at.to_rfc3339(),
                    updated_at: t.updated_at.to_rfc3339(),
                })
                .collect();

        let notes =
            PgNoteRepository::list_by_workspace_in_tx(tenant.executor(), org_id, workspace_id)
                .await?
                .into_iter()
                .map(|n| ExportNote {
                    id: n.id.to_string(),
                    title: n.title,
                    content: n.content,
                    author_id: n.author_id.to_string(),
                    created_at: n.created_at.to_rfc3339(),
                    updated_at: n.updated_at.to_rfc3339(),
                })
                .collect();

        let channels = collect_workspace_channels(tenant.executor(), workspace_id).await?;
        let file_repo = PgFileRepository::new(pool.clone());
        let files =
            collect_workspace_files(&file_repo, tenant.executor(), org_id, workspace_id).await?;

        let payload = WorkspaceExport {
            exported_at: chrono::Utc::now().to_rfc3339(),
            organization_id: org_id.to_string(),
            workspace: WorkspaceResponse::from(workspace),
            members,
            tasks,
            notes,
            channels,
            files,
        };
        serde_json::to_string(&payload).map_err(|e| Error::Internal(e.to_string()))
    }
    .await;

    let body = finish_tenant_tx(tenant, outcome).await?;
    let mut response = Response::new(axum::body::Body::from(body));
    let headers = response.headers_mut();
    let _ = headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    let filename = format!("attachment; filename=\"flora-workspace-{workspace_id}-export.json\"");
    let disposition = HeaderValue::from_str(&filename)
        .map_err(|e| Error::Internal(format!("invalid export filename: {e}")))?;
    let _ = headers.insert(header::CONTENT_DISPOSITION, disposition);
    Ok(response)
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
