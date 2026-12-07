//! Note models - lightweight markdown documents scoped to a workspace.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

/// A markdown note owned by a workspace.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Note {
    /// Unique identifier.
    pub id: Uuid,
    /// Organization that owns the note.
    pub organization_id: Uuid,
    /// Workspace that owns the note.
    pub workspace_id: Uuid,
    /// User who created the note.
    pub author_id: Uuid,
    /// Note title.
    pub title: String,
    /// Markdown content.
    pub content: String,
    /// Soft-delete flag.
    pub is_deleted: bool,
    /// When the note was created.
    pub created_at: DateTime<Utc>,
    /// When the note was last updated.
    pub updated_at: DateTime<Utc>,
}

impl Note {
    /// Creates a new note.
    #[must_use]
    pub fn new(workspace_id: Uuid, organization_id: Uuid, author_id: Uuid, title: &str) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            organization_id,
            workspace_id,
            author_id,
            title: title.to_owned(),
            content: String::new(),
            is_deleted: false,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Input for creating a note.
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateNoteInput {
    /// Workspace that will own the note.
    pub workspace_id: Uuid,
    /// Note title (1-255 characters).
    #[validate(length(min = 1, max = 255, message = "title must be 1-255 characters"))]
    pub title: String,
    /// Optional markdown content (max 50000 characters).
    #[validate(length(max = 50000, message = "content must be at most 50000 characters"))]
    pub content: Option<String>,
}

/// Input for updating a note; omitted fields are unchanged.
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateNoteInput {
    /// New title (1-255 characters).
    #[validate(length(min = 1, max = 255, message = "title must be 1-255 characters"))]
    pub title: Option<String>,
    /// New markdown content (max 50000 characters).
    #[validate(length(max = 50000, message = "content must be at most 50000 characters"))]
    pub content: Option<String>,
}
