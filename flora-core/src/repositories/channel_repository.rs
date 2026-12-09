//! Channel repository implementation using `PostgreSQL` + sqlx.

use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::Channel;
use crate::traits::ChannelRepository;

/// `PostgreSQL` implementation of the `ChannelRepository` trait.
#[derive(Debug)]
pub struct PgChannelRepository {
    pool: PgPool,
}

impl PgChannelRepository {
    /// Creates a new `PgChannelRepository`.
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Finds a channel through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_id_in_tx(
        executor: &mut PgConnection,
        id: Uuid,
    ) -> Result<Option<Channel>> {
        let channel = sqlx::query_as::<_, Channel>(
            "SELECT id, workspace_id, organization_id, name, type, created_at, updated_at, is_deleted, deleted_at
             FROM channels
             WHERE id = $1 AND NOT is_deleted",
        )
        .bind(id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(channel)
    }

    /// Lists channels in a workspace through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_workspace_id_in_tx(
        executor: &mut PgConnection,
        workspace_id: Uuid,
    ) -> Result<Vec<Channel>> {
        let channels = sqlx::query_as::<_, Channel>(
            "SELECT id, workspace_id, organization_id, name, type, created_at, updated_at, is_deleted, deleted_at
             FROM channels
             WHERE workspace_id = $1 AND NOT is_deleted
             ORDER BY name",
        )
        .bind(workspace_id)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(channels)
    }

    /// Creates a channel through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert fails.
    pub async fn create_in_tx(executor: &mut PgConnection, channel: &Channel) -> Result<Channel> {
        let created = sqlx::query_as::<_, Channel>(
            "INSERT INTO channels (id, workspace_id, organization_id, name, type)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING id, workspace_id, organization_id, name, type, created_at, updated_at, is_deleted, deleted_at",
        )
        .bind(channel.id)
        .bind(channel.workspace_id)
        .bind(channel.organization_id)
        .bind(&channel.name)
        .bind(&channel.channel_type)
        .fetch_one(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    /// Renames a channel scoped to an organization through a tenant-bound
    /// transaction executor (185). Returns `None` when no row matches
    /// `(id, organization_id)` — cross-org channels are invisible here.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn update_name_in_tx(
        executor: &mut PgConnection,
        organization_id: Uuid,
        id: Uuid,
        name: &str,
    ) -> Result<Option<Channel>> {
        let updated = sqlx::query_as::<_, Channel>(
            "UPDATE channels
             SET name = $3, updated_at = NOW()
             WHERE id = $1 AND organization_id = $2 AND NOT is_deleted
             RETURNING id, workspace_id, organization_id, name, type, created_at, updated_at, is_deleted, deleted_at",
        )
        .bind(id)
        .bind(organization_id)
        .bind(name)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(updated)
    }

    /// Deletes a channel scoped to an organization through a tenant-bound
    /// transaction executor (185; soft since 187). Messages survive for
    /// a later restore. Returns `false` when no live row matches.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn delete_in_tx(
        executor: &mut PgConnection,
        organization_id: Uuid,
        id: Uuid,
    ) -> Result<bool> {
        // 187: soft delete — mark the row; messages survive for restore.
        let result = sqlx::query(
            "UPDATE channels SET is_deleted = TRUE, deleted_at = NOW(), updated_at = NOW() \
             WHERE id = $1 AND organization_id = $2 AND NOT is_deleted",
        )
        .bind(id)
        .bind(organization_id)
        .execute(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(result.rows_affected() > 0)
    }

    /// Finds a soft-deleted channel scoped to an organization (187), for
    /// the restore path. Live channels are invisible here.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_deleted_in_tx(
        executor: &mut PgConnection,
        organization_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Channel>> {
        let channel = sqlx::query_as::<_, Channel>(
            "SELECT id, workspace_id, organization_id, name, type, created_at, updated_at, \
                    is_deleted, deleted_at
             FROM channels
             WHERE id = $1 AND organization_id = $2 AND is_deleted",
        )
        .bind(id)
        .bind(organization_id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(channel)
    }

    /// Lists soft-deleted channels of a workspace, newest deletion first
    /// (189), for the gated deleted listing. Callers must apply the restore
    /// permission gate before exposing this.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn list_deleted_by_workspace_in_tx(
        executor: &mut PgConnection,
        organization_id: Uuid,
        workspace_id: Uuid,
    ) -> Result<Vec<Channel>> {
        let channels = sqlx::query_as::<_, Channel>(
            "SELECT id, workspace_id, organization_id, name, type, created_at, updated_at, \
                    is_deleted, deleted_at
             FROM channels
             WHERE workspace_id = $1 AND organization_id = $2 AND is_deleted
             ORDER BY deleted_at DESC",
        )
        .bind(workspace_id)
        .bind(organization_id)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(channels)
    }

    /// Restores a soft-deleted channel (187). Returns `None` when no
    /// deleted row matches `(id, organization_id)`.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn restore_in_tx(
        executor: &mut PgConnection,
        organization_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Channel>> {
        let restored = sqlx::query_as::<_, Channel>(
            "UPDATE channels
             SET is_deleted = FALSE, deleted_at = NULL, updated_at = NOW()
             WHERE id = $1 AND organization_id = $2 AND is_deleted
             RETURNING id, workspace_id, organization_id, name, type, created_at, updated_at, \
                       is_deleted, deleted_at",
        )
        .bind(id)
        .bind(organization_id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(restored)
    }
}

#[async_trait]
impl ChannelRepository for PgChannelRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Channel>> {
        let channel = sqlx::query_as::<_, Channel>(
            "SELECT id, workspace_id, organization_id, name, type, created_at, updated_at, is_deleted, deleted_at
             FROM channels
             WHERE id = $1 AND NOT is_deleted",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(channel)
    }

    async fn find_by_workspace_id(&self, workspace_id: Uuid) -> Result<Vec<Channel>> {
        let channels = sqlx::query_as::<_, Channel>(
            "SELECT id, workspace_id, organization_id, name, type, created_at, updated_at, is_deleted, deleted_at
             FROM channels
             WHERE workspace_id = $1 AND NOT is_deleted
             ORDER BY name",
        )
        .bind(workspace_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(channels)
    }

    async fn create(&self, channel: Channel) -> Result<Channel> {
        let created = sqlx::query_as::<_, Channel>(
            "INSERT INTO channels (id, workspace_id, organization_id, name, type)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING id, workspace_id, organization_id, name, type, created_at, updated_at, is_deleted, deleted_at",
        )
        .bind(channel.id)
        .bind(channel.workspace_id)
        .bind(channel.organization_id)
        .bind(&channel.name)
        .bind(channel.channel_type)
        .fetch_one(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    async fn update(&self, id: Uuid, channel: Channel) -> Result<Channel> {
        let updated = sqlx::query_as::<_, Channel>(
            "UPDATE channels
             SET name = $2, type = $3
             WHERE id = $1 AND NOT is_deleted
             RETURNING id, workspace_id, organization_id, name, type, created_at, updated_at, is_deleted, deleted_at",
        )
        .bind(id)
        .bind(&channel.name)
        .bind(channel.channel_type)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::ChannelNotFound(id.to_string()))?;
        Ok(updated)
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query(
            "UPDATE channels SET is_deleted = TRUE, deleted_at = NOW(), updated_at = NOW() \
             WHERE id = $1 AND NOT is_deleted",
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::ChannelNotFound(id.to_string()));
        }
        Ok(())
    }
}
