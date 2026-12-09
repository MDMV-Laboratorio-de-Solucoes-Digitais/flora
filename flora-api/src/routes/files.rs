//! File upload and management routes.

use axum::{
    Router,
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Json, Response},
    routing::{delete, get, post},
};
use futures::TryStreamExt;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use tokio_util::io::ReaderStream;
use uuid::Uuid;

use flora_core::error::{Error, Result};
use flora_core::models::{Pagination, Permission};
use flora_core::rls::{TenantTx, begin_tenant};
use flora_core::services::StagedUpload;

use crate::AppState;
use crate::extractors::AuthExtractor;
use crate::tenant::{
    ensure_any_permission_in_tx, ensure_user_in_org_in_tx, ensure_workspace_in_org_in_tx,
};

/// File-upload policy (181): file writers, or any admin.
const FILE_WRITE_PERMISSIONS: &[Permission] = &[
    Permission::FileWrite,
    Permission::WorkspaceAdmin,
    Permission::OrgAdmin,
];

/// File-delete policy (181): deleters, or any admin. The owner may always
/// delete their own file (pre-existing rule); admins moderate others' files.
const FILE_DELETE_PERMISSIONS: &[Permission] = &[
    Permission::FileDelete,
    Permission::WorkspaceAdmin,
    Permission::OrgAdmin,
];

/// Request body for legacy metadata-only upload.
#[derive(Debug, Deserialize)]
pub struct UploadFileRequest {
    /// The workspace ID.
    pub workspace_id: Uuid,
    /// The file name.
    pub name: String,
    /// The file MIME type.
    pub file_type: String,
    /// The file size in bytes.
    pub size_bytes: u64,
}

/// Minimal file metadata response (legacy/metadata endpoint).
#[derive(Debug, Serialize)]
pub struct FileResponse {
    /// The file ID.
    pub id: String,
    /// The file name.
    pub name: String,
    /// The file MIME type.
    pub file_type: String,
    /// The file size in bytes.
    pub size_bytes: u64,
    /// The owner's user ID.
    pub owner_id: String,
    /// Optional workspace ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    /// The creation timestamp.
    pub created_at: String,
}

/// Frontend-compatible file attachment response.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileAttachmentResponse {
    /// The file ID.
    pub id: String,
    /// The file name.
    pub file_name: String,
    /// The file MIME type.
    pub mime_type: String,
    /// The file size in bytes.
    pub byte_size: u64,
    /// Download URL.
    pub rust_fs_url: String,
    /// Upload timestamp.
    pub uploaded_at: String,
    /// Owner user ID (183: lets the UI show delete to the owner).
    pub owner_id: String,
}

#[derive(Debug, Deserialize)]
struct UploadQuery {
    workspace_id: Option<Uuid>,
}

/// Query parameters for `GET /api/v1/files`.
#[derive(Debug, Deserialize)]
pub struct ListFilesQuery {
    /// Required workspace ID scoped to the session organization.
    pub workspace_id: Option<Uuid>,
    /// Optional page size clamped to `1..=100` (default `50`).
    pub limit: Option<usize>,
}

/// Creates the files router.
pub fn create_files_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_files).post(upload_file_metadata))
        .route("/upload", post(upload_file_multipart))
        .route("/download/{id}", get(download_file))
        .route("/{id}/download", get(download_file))
        .route("/{id}", get(get_file))
        .route("/{id}", delete(delete_file))
}

fn require_org_uuid(auth: &AuthExtractor) -> Result<Uuid> {
    auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })
}

async fn ensure_member_in_tx(
    state: &AppState,
    conn: &mut PgConnection,
    org_id: Uuid,
    user_id: Uuid,
) -> Result<()> {
    match ensure_user_in_org_in_tx(state, conn, org_id, user_id).await {
        Ok(()) => Ok(()),
        // The shared guard reports a missing member as a validation error; the
        // files routes keep their 403 semantics for non-members.
        Err(Error::Validation { field, .. }) if field == "assignee_id" => {
            Err(Error::Forbidden("Not a member".to_string()))
        }
        Err(err) => Err(err),
    }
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

async fn validate_membership(state: &AppState, org_id: Uuid, user_id: Uuid) -> Result<()> {
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome =
        async { ensure_member_in_tx(state, tenant.executor(), org_id, user_id).await }.await;
    finish_tenant_tx(tenant, outcome).await
}

/// Short preflight for upload: rejects non-members / foreign workspaces before
/// any bytes are written to storage. The write path repeats the guards.
async fn validate_tenant_scope(
    state: &AppState,
    org_id: Uuid,
    user_id: Uuid,
    workspace_id: Uuid,
) -> Result<()> {
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        ensure_member_in_tx(state, tenant.executor(), org_id, user_id).await?;
        ensure_workspace_in_org_in_tx(state, tenant.executor(), org_id, workspace_id).await?;
        // 181: the upload write permission is checked in this preflight, so
        // a denied upload never stages bytes (the persist path re-checks).
        ensure_any_permission_in_tx(
            &*state,
            tenant.executor(),
            org_id,
            user_id,
            FILE_WRITE_PERMISSIONS,
        )
        .await
    }
    .await;
    finish_tenant_tx(tenant, outcome).await
}

fn to_attachment(file: &flora_core::models::File) -> FileAttachmentResponse {
    FileAttachmentResponse {
        id: file.id.to_string(),
        file_name: file.name.clone(),
        mime_type: file.file_type.clone(),
        byte_size: u64::try_from(file.size_bytes).unwrap_or(0),
        rust_fs_url: format!("/api/v1/files/download/{}", file.id),
        uploaded_at: file.created_at.to_rfc3339(),
        owner_id: file.owner_id.to_string(),
    }
}

fn to_file_response(file: &flora_core::models::File) -> FileResponse {
    FileResponse {
        id: file.id.to_string(),
        name: file.name.clone(),
        file_type: file.file_type.clone(),
        size_bytes: u64::try_from(file.size_bytes).unwrap_or(0),
        owner_id: file.owner_id.to_string(),
        workspace_id: file.workspace_id.map(|id| id.to_string()),
        created_at: file.created_at.to_rfc3339(),
    }
}

/// `POST /api/v1/files/upload` — Stream-upload a binary file (multipart/form-data).
#[expect(
    clippy::too_many_lines,
    reason = "multipart parsing, staged-byte cleanup and the short tenant write share one error path"
)]
async fn upload_file_multipart(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Query(query): Query<UploadQuery>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<FileAttachmentResponse>)> {
    let org_id = require_org_uuid(&auth)?;
    let user_id = auth.user_id;
    validate_membership(&state, org_id, user_id).await?;

    let mut cleanup_path: Option<String> = None;
    let parsed = async {
        let mut workspace_id = query.workspace_id;
        let mut staged: Option<StagedUpload> = None;

        while let Some(field) = multipart
            .next_field()
            .await
            .map_err(|e| Error::Validation {
                field: "multipart".to_string(),
                message: format!("invalid multipart payload: {e}"),
            })?
        {
            let field_name = field.name().unwrap_or_default().to_string();
            match field_name.as_str() {
                "workspace_id" | "workspaceId" => {
                    let text = field.text().await.map_err(|e| Error::Validation {
                        field: "workspace_id".to_string(),
                        message: format!("invalid workspace_id: {e}"),
                    })?;
                    let parsed = Uuid::parse_str(text.trim()).map_err(|_| Error::Validation {
                        field: "workspace_id".to_string(),
                        message: "workspace_id must be a valid UUID".to_string(),
                    })?;
                    workspace_id = Some(parsed);
                }
                "file" => {
                    if staged.is_some() {
                        return Err(Error::Validation {
                            field: "file".to_string(),
                            message: "only one file upload is supported per request".to_string(),
                        });
                    }
                    let name = field
                        .file_name()
                        .map_or_else(|| "file".to_string(), ToString::to_string);
                    let mime = field.content_type().map_or_else(
                        || "application/octet-stream".to_string(),
                        ToString::to_string,
                    );
                    let ws = workspace_id.ok_or_else(|| Error::Validation {
                        field: "workspace_id".to_string(),
                        message:
                            "workspace_id is required as query parameter or as a form field before file"
                                .to_string(),
                    })?;
                    validate_tenant_scope(&state, org_id, user_id, ws).await?;

                    let reader =
                        tokio_util::io::StreamReader::new(TryStreamExt::map_err(field, |e| {
                            std::io::Error::other(e.to_string())
                        }));
                    let result = state
                        .file_service
                        .stage_upload(org_id, ws, user_id, &name, &mime, reader)
                        .await?;
                    cleanup_path = Some(result.storage_path.clone());
                    staged = Some(result);
                }
                _ => {
                    // ignore unknown fields
                }
            }
        }

        let staged = staged.ok_or_else(|| Error::Validation {
            field: "file".to_string(),
            message: "file field is required".to_string(),
        })?;
        let ws = workspace_id.ok_or_else(|| Error::Validation {
            field: "workspace_id".to_string(),
            message: "workspace_id is required as query parameter or as a form field before file"
                .to_string(),
        })?;
        Ok((staged, ws))
    }
    .await;

    let (staged, ws) = match parsed {
        Ok(value) => value,
        Err(err) => {
            if let Some(path) = cleanup_path.as_deref() {
                state.file_service.discard_staged_path(path).await;
            }
            return Err(err);
        }
    };
    let storage_path = staged.storage_path.clone();

    let mut tenant = match begin_tenant(&state.db_pool, org_id).await {
        Ok(tenant) => tenant,
        Err(err) => {
            state.file_service.discard_staged_path(&storage_path).await;
            return Err(err);
        }
    };

    let outcome = async {
        ensure_member_in_tx(&state, tenant.executor(), org_id, user_id).await?;
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, ws).await?;
        // 181: persisting an upload requires the declared file-write permission.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            FILE_WRITE_PERMISSIONS,
        )
        .await?;
        state
            .file_service
            .persist_staged_upload_in_tx(tenant.executor(), staged)
            .await
    }
    .await;

    let persisted = match outcome {
        Ok(persisted) => {
            if let Err(err) = tenant.reassert().await {
                let _ = tenant.rollback().await;
                state.file_service.discard_staged_path(&storage_path).await;
                return Err(err);
            }
            match tenant.commit().await {
                Ok(()) => persisted,
                Err(err) => {
                    // A commit error is ambiguous: the row may exist. Keep the
                    // staged bytes for reconciliation instead of orphaning a row.
                    tracing::warn!(
                        error = %err,
                        storage_path = %storage_path,
                        "upload commit outcome is ambiguous; staged bytes retained"
                    );
                    return Err(err);
                }
            }
        }
        Err(err) => {
            let _ = tenant.rollback().await;
            state.file_service.discard_staged_path(&storage_path).await;
            return Err(err);
        }
    };

    Ok((StatusCode::CREATED, Json(to_attachment(&persisted.file))))
}

/// `POST /api/v1/files` — Legacy metadata-only file record creation.
async fn upload_file_metadata(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<UploadFileRequest>,
) -> Result<(StatusCode, Json<FileResponse>)> {
    let org_id = require_org_uuid(&auth)?;
    let user_id = auth.user_id;
    let workspace_id = req.workspace_id;

    let input = flora_core::models::CreateFileInput {
        name: req.name,
        file_type: req.file_type,
        workspace_id,
        metadata: None,
    };

    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        ensure_member_in_tx(&state, tenant.executor(), org_id, user_id).await?;
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, workspace_id).await?;
        // 181: uploading requires the declared file-write permission.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            FILE_WRITE_PERMISSIONS,
        )
        .await?;
        state
            .file_service
            .create_file_in_tx(tenant.executor(), org_id, input, user_id, req.size_bytes)
            .await
    }
    .await;
    let created = finish_tenant_tx(tenant, outcome).await?;

    Ok((StatusCode::CREATED, Json(to_file_response(&created))))
}

/// `GET /api/v1/files/{id}` — Get file metadata.
async fn get_file(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(file_id): Path<Uuid>,
) -> Result<Json<FileResponse>> {
    let org_id = require_org_uuid(&auth)?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        ensure_member_in_tx(&state, tenant.executor(), org_id, auth.user_id).await?;
        let file = state
            .file_service
            .get_file_in_tx(tenant.executor(), file_id)
            .await?;
        if file.organization_id != org_id || file.is_deleted {
            return Err(Error::FileNotFound(file_id.to_string()));
        }
        Ok(file)
    }
    .await;
    let file = finish_tenant_tx(tenant, outcome).await?;

    Ok(Json(to_file_response(&file)))
}

/// `GET /api/v1/files/download/{id}` — Stream-download a file.
async fn download_file(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(file_id): Path<Uuid>,
) -> Result<Response> {
    let org_id = require_org_uuid(&auth)?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        ensure_member_in_tx(&state, tenant.executor(), org_id, auth.user_id).await?;
        let file = state
            .file_service
            .get_file_in_tx(tenant.executor(), file_id)
            .await?;
        if file.organization_id != org_id || file.is_deleted {
            return Err(Error::FileNotFound(file_id.to_string()));
        }
        Ok(file)
    }
    .await;
    let file = finish_tenant_tx(tenant, outcome).await?;

    let f = state.file_service.open_file_for_download(&file).await?;
    let stream = ReaderStream::new(f);
    let body = Body::from_stream(stream);

    let mut response = body.into_response();
    let headers = response.headers_mut();
    let _ = headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&file.file_type)
            .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
    );
    if let Ok(len) = HeaderValue::from_str(&file.size_bytes.max(0).to_string()) {
        let _ = headers.insert(header::CONTENT_LENGTH, len);
    }
    let _ = headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    // Basic attachment disposition with sanitized filename
    let safe_name: String = file
        .name
        .chars()
        .filter(|c| c.is_ascii_graphic() && *c != '"' && *c != '\\')
        .collect();
    let disp = format!(
        "attachment; filename=\"{}\"",
        if safe_name.is_empty() {
            "file"
        } else {
            &safe_name
        }
    );
    if let Ok(v) = HeaderValue::from_str(&disp) {
        let _ = headers.insert(header::CONTENT_DISPOSITION, v);
    }
    Ok(response)
}

/// `DELETE /api/v1/files/{id}` — Soft-delete a file.
async fn delete_file(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(file_id): Path<Uuid>,
) -> Result<StatusCode> {
    let org_id = require_org_uuid(&auth)?;
    let user_id = auth.user_id;

    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        ensure_member_in_tx(&state, tenant.executor(), org_id, user_id).await?;
        let file = state
            .file_service
            .get_file_in_tx(tenant.executor(), file_id)
            .await?;
        if file.organization_id != org_id {
            return Err(Error::FileNotFound(file_id.to_string()));
        }
        // 181: the owner may delete their own file; anyone else needs the
        // declared delete permission (or admin) to moderate it. Only a
        // Forbidden guard denial is remapped — real DB errors propagate.
        if file.owner_id != user_id {
            ensure_any_permission_in_tx(
                &state,
                tenant.executor(),
                org_id,
                user_id,
                FILE_DELETE_PERMISSIONS,
            )
            .await
            .map_err(|err| {
                if matches!(err, Error::Forbidden(_)) {
                    Error::Forbidden("only the file owner can delete it".to_string())
                } else {
                    err
                }
            })?;
        }
        state
            .file_service
            .soft_delete_file_in_tx(tenant.executor(), file_id)
            .await
    }
    .await;
    let file = finish_tenant_tx(tenant, outcome).await?;
    state.file_service.delete_stored_file(&file).await;
    Ok(StatusCode::NO_CONTENT)
}

const fn resolve_list_limit(limit: Option<usize>) -> usize {
    match limit {
        Some(value) if value < 1 => 1,
        Some(value) if value > 100 => 100,
        Some(value) => value,
        None => 50,
    }
}

/// `GET /api/v1/files` — List persisted files in a workspace of the current organization.
async fn list_files(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Query(query): Query<ListFilesQuery>,
) -> Result<Json<Vec<FileAttachmentResponse>>> {
    let org_id = require_org_uuid(&auth)?;
    let workspace_id = query.workspace_id;
    let limit = resolve_list_limit(query.limit);

    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        ensure_member_in_tx(&state, tenant.executor(), org_id, auth.user_id).await?;
        let workspace_id = workspace_id.ok_or_else(|| Error::Validation {
            field: "workspace_id".to_string(),
            message: "workspace_id query parameter is required".to_string(),
        })?;
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, workspace_id).await?;
        state
            .file_service
            .list_files_in_tx(
                tenant.executor(),
                org_id,
                workspace_id,
                Pagination { limit, offset: 0 },
            )
            .await
    }
    .await;
    let page = finish_tenant_tx(tenant, outcome).await?;

    Ok(Json(page.items.iter().map(to_attachment).collect()))
}

#[cfg(test)]
mod tests {
    use flora_core::models::File;
    use uuid::Uuid;

    use super::{resolve_list_limit, to_attachment};

    #[test]
    fn test_resolve_list_limit_defaults_and_clamps() {
        assert_eq!(resolve_list_limit(None), 50);
        assert_eq!(resolve_list_limit(Some(0)), 1);
        assert_eq!(resolve_list_limit(Some(25)), 25);
        assert_eq!(resolve_list_limit(Some(100)), 100);
        assert_eq!(resolve_list_limit(Some(250)), 100);
    }

    #[test]
    fn test_to_attachment_maps_fields_and_clamps_negative_size() {
        let org_id = Uuid::now_v7();
        let owner_id = Uuid::now_v7();
        let mut file = File::new(
            org_id,
            owner_id,
            "text/plain".to_string(),
            "report.txt".to_string(),
            512,
            "orgs/x/files/y".to_string(),
        );
        let mapped = to_attachment(&file);
        assert_eq!(mapped.id, file.id.to_string());
        assert_eq!(mapped.file_name, "report.txt");
        assert_eq!(mapped.mime_type, "text/plain");
        assert_eq!(mapped.byte_size, 512);
        assert_eq!(
            mapped.rust_fs_url,
            format!("/api/v1/files/download/{}", file.id)
        );

        file.size_bytes = -1;
        assert_eq!(to_attachment(&file).byte_size, 0);
    }
}
