//! Message repository implementation using `PostgreSQL` + sqlx.

use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::{Message, Pagination};
use crate::traits::MessageRepository;

/// `PostgreSQL` implementation of the `MessageRepository` trait.
#[derive(Debug)]
pub struct PgMessageRepository {
    pool: PgPool,
}

impl PgMessageRepository {
    /// Creates a new `PgMessageRepository`.
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Finds a message through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_id_in_tx(
        executor: &mut PgConnection,
        id: Uuid,
    ) -> Result<Option<Message>> {
        let message = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(message)
    }

    /// Lists a channel's messages through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_channel_id_in_tx(
        executor: &mut PgConnection,
        channel_id: Uuid,
        pagination: Pagination,
    ) -> Result<crate::models::Page<Message>> {
        let limit = pagination.resolved_limit();
        let messages = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE channel_id = $1 AND is_deleted = false
             ORDER BY created_at DESC, id DESC
             LIMIT $2",
        )
        .bind(channel_id)
        .bind(limit)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(messages, None))
    }

    /// Lists the messages that follow a cursor through an already tenant-bound
    /// transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails or the cursor message does not exist
    /// in the channel.
    pub async fn find_by_channel_id_after_in_tx(
        executor: &mut PgConnection,
        channel_id: Uuid,
        after_id: Uuid,
        limit: usize,
    ) -> Result<Vec<Message>> {
        let reference = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE id = $1",
        )
        .bind(after_id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::MessageNotFound(after_id.to_string()))?;

        if reference.channel_id != channel_id {
            return Err(Error::MessageNotFound(after_id.to_string()));
        }

        let limit = i64::try_from(limit.min(200)).unwrap_or(200);
        let messages = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE channel_id = $1
               AND (created_at, id) > ($2, $3)
             ORDER BY created_at ASC, id ASC
             LIMIT $4",
        )
        .bind(channel_id)
        .bind(reference.created_at)
        .bind(reference.id)
        .bind(limit)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(messages)
    }

    /// Lists every active message of one channel for export, without pagination.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn list_all_for_export_in_tx(
        executor: &mut PgConnection,
        channel_id: Uuid,
    ) -> Result<Vec<Message>> {
        let messages = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE channel_id = $1 AND is_deleted = false
             ORDER BY created_at ASC, id ASC",
        )
        .bind(channel_id)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(messages)
    }

    /// Creates a message through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert fails.
    pub async fn create_in_tx(executor: &mut PgConnection, message: &Message) -> Result<Message> {
        let created = sqlx::query_as::<_, Message>(
            "INSERT INTO messages (id, channel_id, organization_id, sender_id, content, thread_id)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING id, channel_id, organization_id, sender_id, content, thread_id,
                       is_edited, is_deleted, created_at, updated_at",
        )
        .bind(message.id)
        .bind(message.channel_id)
        .bind(message.organization_id)
        .bind(message.sender_id)
        .bind(&message.content)
        .bind(message.thread_id)
        .fetch_one(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    /// Updates a message through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails or the message does not exist.
    pub async fn update_in_tx(
        executor: &mut PgConnection,
        id: Uuid,
        message: &Message,
    ) -> Result<Message> {
        let updated = sqlx::query_as::<_, Message>(
            "UPDATE messages
             SET content = $2, is_edited = true
             WHERE id = $1
             RETURNING id, channel_id, organization_id, sender_id, content, thread_id,
                       is_edited, is_deleted, created_at, updated_at",
        )
        .bind(id)
        .bind(&message.content)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::MessageNotFound(id.to_string()))?;
        Ok(updated)
    }

    /// Soft-deletes a message through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails or the message does not exist.
    pub async fn soft_delete_in_tx(executor: &mut PgConnection, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE messages SET is_deleted = true WHERE id = $1")
            .bind(id)
            .execute(&mut *executor)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::MessageNotFound(id.to_string()));
        }
        Ok(())
    }
}

#[async_trait]
impl MessageRepository for PgMessageRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Message>> {
        let message = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(message)
    }

    async fn find_by_channel_id(
        &self,
        channel_id: Uuid,
        pagination: Pagination,
    ) -> Result<crate::models::Page<Message>> {
        let limit = pagination.resolved_limit();
        let messages = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE channel_id = $1 AND is_deleted = false
             ORDER BY created_at DESC, id DESC
             LIMIT $2",
        )
        .bind(channel_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(messages, None))
    }

    async fn find_by_channel_id_after(
        &self,
        channel_id: Uuid,
        after_id: Uuid,
        limit: usize,
    ) -> Result<Vec<Message>> {
        let reference = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE id = $1",
        )
        .bind(after_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::MessageNotFound(after_id.to_string()))?;

        if reference.channel_id != channel_id {
            return Err(Error::MessageNotFound(after_id.to_string()));
        }

        let limit = i64::try_from(limit.min(200)).unwrap_or(200);
        let messages = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE channel_id = $1
               AND (created_at, id) > ($2, $3)
             ORDER BY created_at ASC, id ASC
             LIMIT $4",
        )
        .bind(channel_id)
        .bind(reference.created_at)
        .bind(reference.id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(messages)
    }

    async fn find_by_sender_id(
        &self,
        sender_id: Uuid,
        pagination: Pagination,
    ) -> Result<crate::models::Page<Message>> {
        let limit = pagination.resolved_limit();
        let messages = sqlx::query_as::<_, Message>(
            "SELECT id, channel_id, organization_id, sender_id, content, thread_id,
                    is_edited, is_deleted, created_at, updated_at
             FROM messages
             WHERE sender_id = $1 AND is_deleted = false
             ORDER BY created_at DESC
             LIMIT $2",
        )
        .bind(sender_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(messages, None))
    }

    async fn create(&self, message: Message) -> Result<Message> {
        let created = sqlx::query_as::<_, Message>(
            "INSERT INTO messages (id, channel_id, organization_id, sender_id, content, thread_id)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING id, channel_id, organization_id, sender_id, content, thread_id,
                       is_edited, is_deleted, created_at, updated_at",
        )
        .bind(message.id)
        .bind(message.channel_id)
        .bind(message.organization_id)
        .bind(message.sender_id)
        .bind(&message.content)
        .bind(message.thread_id)
        .fetch_one(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    async fn update(&self, id: Uuid, message: Message) -> Result<Message> {
        let updated = sqlx::query_as::<_, Message>(
            "UPDATE messages
             SET content = $2, is_edited = true
             WHERE id = $1
             RETURNING id, channel_id, organization_id, sender_id, content, thread_id,
                       is_edited, is_deleted, created_at, updated_at",
        )
        .bind(id)
        .bind(&message.content)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::MessageNotFound(id.to_string()))?;
        Ok(updated)
    }

    async fn soft_delete(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE messages SET is_deleted = true WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::MessageNotFound(id.to_string()));
        }
        Ok(())
    }

    async fn restore(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE messages SET is_deleted = false WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::MessageNotFound(id.to_string()));
        }
        Ok(())
    }
}
