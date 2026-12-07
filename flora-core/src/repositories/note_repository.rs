//! Note repository implementation using `PostgreSQL` + sqlx.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::Note;

/// Stateless `PostgreSQL` persistence helpers for notes.
#[derive(Debug)]
pub struct PgNoteRepository;

impl PgNoteRepository {
    /// Inserts a note through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert fails.
    pub async fn create_in_tx(executor: &mut PgConnection, note: &Note) -> Result<Note> {
        let created = sqlx::query_as::<_, Note>(
            "INSERT INTO notes (id, organization_id, workspace_id, author_id, title, content)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING id, organization_id, workspace_id, author_id, title, content,
                       is_deleted, created_at, updated_at",
        )
        .bind(note.id)
        .bind(note.organization_id)
        .bind(note.workspace_id)
        .bind(note.author_id)
        .bind(&note.title)
        .bind(&note.content)
        .fetch_one(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    /// Finds an active note by id inside the organization, through an already
    /// tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_id_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        note_id: Uuid,
    ) -> Result<Option<Note>> {
        let note = sqlx::query_as::<_, Note>(
            "SELECT id, organization_id, workspace_id, author_id, title, content,
                    is_deleted, created_at, updated_at
             FROM notes
             WHERE id = $1 AND organization_id = $2 AND is_deleted = false",
        )
        .bind(note_id)
        .bind(org_id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(note)
    }

    /// Lists active notes of one workspace, newest update first.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn list_by_workspace_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        workspace_id: Uuid,
    ) -> Result<Vec<Note>> {
        let notes = sqlx::query_as::<_, Note>(
            "SELECT id, organization_id, workspace_id, author_id, title, content,
                    is_deleted, created_at, updated_at
             FROM notes
             WHERE organization_id = $1 AND workspace_id = $2 AND is_deleted = false
             ORDER BY updated_at DESC, id DESC",
        )
        .bind(org_id)
        .bind(workspace_id)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(notes)
    }

    /// Updates title/content of an active note; `None` leaves the field as is.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails.
    pub async fn update_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        note_id: Uuid,
        title: Option<&str>,
        content: Option<&str>,
    ) -> Result<Option<Note>> {
        let updated = sqlx::query_as::<_, Note>(
            "UPDATE notes
             SET title = COALESCE($3, title),
                 content = COALESCE($4, content),
                 updated_at = NOW()
             WHERE id = $1 AND organization_id = $2 AND is_deleted = false
             RETURNING id, organization_id, workspace_id, author_id, title, content,
                       is_deleted, created_at, updated_at",
        )
        .bind(note_id)
        .bind(org_id)
        .bind(title)
        .bind(content)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(updated)
    }

    /// Soft-deletes an active note.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails.
    pub async fn soft_delete_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        note_id: Uuid,
    ) -> Result<bool> {
        let result = sqlx::query(
            "UPDATE notes SET is_deleted = true, updated_at = NOW()
             WHERE id = $1 AND organization_id = $2 AND is_deleted = false",
        )
        .bind(note_id)
        .bind(org_id)
        .execute(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(result.rows_affected() == 1)
    }
}
