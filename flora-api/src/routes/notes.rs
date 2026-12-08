//! Note routes for workspace-scoped markdown documents.
//!
//! Handlers run inside a tenant transaction, take the organization from the
//! verified session and validate the workspace selector against it.

use axum::{
    Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, patch, post},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use flora_core::error::{Error, Result};
use flora_core::models::{CreateNoteInput, Note, Permission, UpdateNoteInput};
use flora_core::repositories::PgNoteRepository;
use flora_core::rls::{TenantTx, begin_tenant};

use crate::AppState;
use crate::extractors::AuthExtractor;
use crate::tenant::{
    ensure_any_permission_in_tx, ensure_user_in_org_in_tx, ensure_workspace_in_org_in_tx,
};

/// Write policy for notes (177): workspace writers, or any admin.
const NOTE_WRITE_PERMISSIONS: &[Permission] = &[
    Permission::WorkspaceWrite,
    Permission::WorkspaceAdmin,
    Permission::OrgAdmin,
];

/// Delete policy for notes (177): workspace or org admins only.
const NOTE_DELETE_PERMISSIONS: &[Permission] = &[Permission::WorkspaceAdmin, Permission::OrgAdmin];

/// Query params for listing notes.
#[derive(Debug, Deserialize)]
pub struct ListNotesQuery {
    /// Workspace whose notes are listed.
    pub workspace_id: Option<Uuid>,
}

/// A note returned by the API.
#[derive(Debug, Serialize)]
pub struct NoteResponse {
    /// Note ID.
    pub id: String,
    /// Workspace ID.
    pub workspace_id: String,
    /// Author user ID.
    pub author_id: String,
    /// Title.
    pub title: String,
    /// Markdown content.
    pub content: String,
    /// Creation timestamp.
    pub created_at: String,
    /// Last update timestamp.
    pub updated_at: String,
}

impl From<Note> for NoteResponse {
    fn from(note: Note) -> Self {
        Self {
            id: note.id.to_string(),
            workspace_id: note.workspace_id.to_string(),
            author_id: note.author_id.to_string(),
            title: note.title,
            content: note.content,
            created_at: note.created_at.to_rfc3339(),
            updated_at: note.updated_at.to_rfc3339(),
        }
    }
}

fn require_org(auth: &AuthExtractor) -> Result<Uuid> {
    auth.require_org()
        .map_err(|(_status, message)| Error::Validation {
            field: "organization_id".to_string(),
            message,
        })
}

/// Reasserts the tenant GUC and commits, or rolls back on any handler error.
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

/// Creates the notes router.
pub fn create_notes_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_notes))
        .route("/", post(create_note))
        .route("/{id}", get(get_note))
        .route("/{id}", patch(update_note))
        .route("/{id}", delete(delete_note))
}

/// `GET /api/v1/notes?workspace_id=` - Lists a workspace's active notes.
async fn list_notes(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Query(query): Query<ListNotesQuery>,
) -> Result<Json<Vec<NoteResponse>>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let workspace_id = query.workspace_id.ok_or_else(|| Error::Validation {
        field: "workspace_id".to_string(),
        message: "workspace_id is required".to_string(),
    })?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, user_id).await?;
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, workspace_id).await?;
        let notes =
            PgNoteRepository::list_by_workspace_in_tx(tenant.executor(), org_id, workspace_id)
                .await?;
        Ok(Json(notes.into_iter().map(NoteResponse::from).collect()))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `POST /api/v1/notes` - Creates a note.
async fn create_note(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(mut input): Json<CreateNoteInput>,
) -> Result<(StatusCode, Json<NoteResponse>)> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        // Validate the trimmed title so a whitespace-only value is a 422, not a
        // DB CHECK violation mapped to a 500.
        input.title = input.title.trim().to_string();
        input.validate().map_err(Error::from)?;
        ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, user_id).await?;
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, input.workspace_id)
            .await?;
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            NOTE_WRITE_PERMISSIONS,
        )
        .await?;

        let mut note = Note::new(input.workspace_id, org_id, user_id, &input.title);
        if let Some(content) = input.content {
            note.content = content;
        }
        let created = PgNoteRepository::create_in_tx(tenant.executor(), &note).await?;
        Ok((StatusCode::CREATED, Json(NoteResponse::from(created))))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `GET /api/v1/notes/{id}` - Reads a note.
async fn get_note(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(note_id): Path<Uuid>,
) -> Result<Json<NoteResponse>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, user_id).await?;
        let note = PgNoteRepository::find_by_id_in_tx(tenant.executor(), org_id, note_id)
            .await?
            .ok_or_else(|| Error::NoteNotFound(note_id.to_string()))?;
        Ok(Json(NoteResponse::from(note)))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `PATCH /api/v1/notes/{id}` - Updates a note.
async fn update_note(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(note_id): Path<Uuid>,
    Json(mut input): Json<UpdateNoteInput>,
) -> Result<Json<NoteResponse>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        input.title = input.title.map(|title| title.trim().to_string());
        input.validate().map_err(Error::from)?;
        ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, user_id).await?;
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            NOTE_WRITE_PERMISSIONS,
        )
        .await?;
        let title = input.title.as_deref();
        let updated = PgNoteRepository::update_in_tx(
            tenant.executor(),
            org_id,
            note_id,
            title,
            input.content.as_deref(),
        )
        .await?
        .ok_or_else(|| Error::NoteNotFound(note_id.to_string()))?;
        Ok(Json(NoteResponse::from(updated)))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `DELETE /api/v1/notes/{id}` - Soft-deletes a note.
async fn delete_note(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(note_id): Path<Uuid>,
) -> Result<StatusCode> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, user_id).await?;
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            NOTE_DELETE_PERMISSIONS,
        )
        .await?;
        let deleted =
            PgNoteRepository::soft_delete_in_tx(tenant.executor(), org_id, note_id).await?;
        if !deleted {
            return Err(Error::NoteNotFound(note_id.to_string()));
        }
        Ok(())
    }
    .await;

    finish_tenant_tx(tenant, outcome).await?;
    Ok(StatusCode::NO_CONTENT)
}
