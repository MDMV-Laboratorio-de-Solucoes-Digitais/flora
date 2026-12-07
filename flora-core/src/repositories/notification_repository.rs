//! Notification repository implementation using `PostgreSQL` + sqlx.

use async_trait::async_trait;
use chrono::Utc;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::{Notification, Pagination};
use crate::traits::NotificationRepository;

/// `PostgreSQL` implementation of the `NotificationRepository` trait.
#[derive(Debug)]
pub struct PgNotificationRepository {
    pool: PgPool,
}

impl PgNotificationRepository {
    /// Creates a new `PgNotificationRepository`.
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Finds a notification by ID through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_id_in_tx(
        executor: &mut PgConnection,
        id: Uuid,
    ) -> Result<Option<Notification>> {
        let notification = sqlx::query_as::<_, Notification>(
            "SELECT id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at
             FROM notifications
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(notification)
    }

    /// Finds unread notifications for a user in an organization through an already
    /// tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_unread_by_user_and_organization_in_tx(
        executor: &mut PgConnection,
        user_id: Uuid,
        organization_id: Uuid,
        pagination: &Pagination,
    ) -> Result<crate::models::Page<Notification>> {
        let limit = pagination.resolved_limit();
        let notifications = sqlx::query_as::<_, Notification>(
            "SELECT id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at
             FROM notifications
             WHERE user_id = $1 AND organization_id = $2 AND is_read = false
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(user_id)
        .bind(organization_id)
        .bind(limit)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(notifications, None))
    }

    /// Finds all notifications for a user in an organization through an already
    /// tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_user_and_organization_in_tx(
        executor: &mut PgConnection,
        user_id: Uuid,
        organization_id: Uuid,
        pagination: &Pagination,
    ) -> Result<crate::models::Page<Notification>> {
        let limit = pagination.resolved_limit();
        let notifications = sqlx::query_as::<_, Notification>(
            "SELECT id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at
             FROM notifications
             WHERE user_id = $1 AND organization_id = $2
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(user_id)
        .bind(organization_id)
        .bind(limit)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(notifications, None))
    }

    /// Marks one notification as read through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails or no notification matches the ID.
    pub async fn mark_as_read_in_tx(executor: &mut PgConnection, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE notifications SET is_read = true WHERE id = $1")
            .bind(id)
            .execute(&mut *executor)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::NotificationNotFound(id.to_string()));
        }
        Ok(())
    }

    /// Marks all unread notifications for a user in an organization as read through an
    /// already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn mark_all_as_read_in_organization_in_tx(
        executor: &mut PgConnection,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> Result<()> {
        let _ = sqlx::query(
            "UPDATE notifications
             SET is_read = true, updated_at = NOW()
             WHERE user_id = $1 AND organization_id = $2 AND is_read = false",
        )
        .bind(user_id)
        .bind(organization_id)
        .execute(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(())
    }

    /// Marks unread notifications of one type for a target as read, through an
    /// already tenant-bound transaction executor.
    ///
    /// Used when the underlying resource is read (e.g. a DM conversation), so a
    /// user is not left with a stale unread entry.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn mark_target_as_read_in_tx(
        executor: &mut PgConnection,
        organization_id: Uuid,
        user_id: Uuid,
        event_type: crate::models::NotificationType,
        target_id: Uuid,
    ) -> Result<u64> {
        let result = sqlx::query(
            "UPDATE notifications
             SET is_read = true, updated_at = NOW()
             WHERE organization_id = $1 AND user_id = $2
               AND event_type = $3 AND target_id = $4 AND is_read = false",
        )
        .bind(organization_id)
        .bind(user_id)
        .bind(event_type)
        .bind(target_id)
        .execute(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(result.rows_affected())
    }

    /// Creates a notification through an already tenant-bound transaction executor.
    ///
    /// Conflict-safe: an existing unread notification for the same
    /// `(user_id, event_type, target_id)` suppresses the insert and yields `None`
    /// instead of an error, mirroring the `NotificationRepository` trait's
    /// `create` method.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert fails.
    pub async fn create_in_tx(
        executor: &mut PgConnection,
        notification: &Notification,
    ) -> Result<Option<Notification>> {
        let created = sqlx::query_as::<_, Notification>(
            "INSERT INTO notifications (id, organization_id, user_id, event_type, target_id, target_url)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (user_id, event_type, target_id) WHERE is_read = false DO NOTHING
             RETURNING id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at",
        )
        .bind(notification.id)
        .bind(notification.organization_id)
        .bind(notification.user_id)
        .bind(notification.event_type)
        .bind(notification.target_id)
        .bind(&notification.target_url)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }
}

#[async_trait]
impl NotificationRepository for PgNotificationRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Notification>> {
        let notification = sqlx::query_as::<_, Notification>(
            "SELECT id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at
             FROM notifications
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(notification)
    }

    async fn find_unread_by_user_id(
        &self,
        user_id: Uuid,
        pagination: Pagination,
    ) -> Result<crate::models::Page<Notification>> {
        let limit = pagination.resolved_limit();
        let notifications = sqlx::query_as::<_, Notification>(
            "SELECT id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at
             FROM notifications
             WHERE user_id = $1 AND is_read = false
             ORDER BY created_at DESC
             LIMIT $2",
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(notifications, None))
    }

    async fn find_unread_by_user_and_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        pagination: Pagination,
    ) -> Result<crate::models::Page<Notification>> {
        let limit = pagination.resolved_limit();
        let notifications = sqlx::query_as::<_, Notification>(
            "SELECT id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at
             FROM notifications
             WHERE user_id = $1 AND organization_id = $2 AND is_read = false
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(user_id)
        .bind(organization_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(notifications, None))
    }

    async fn find_by_user_id(
        &self,
        user_id: Uuid,
        pagination: Pagination,
    ) -> Result<crate::models::Page<Notification>> {
        let limit = pagination.resolved_limit();
        let notifications = sqlx::query_as::<_, Notification>(
            "SELECT id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at
             FROM notifications
             WHERE user_id = $1
             ORDER BY created_at DESC
             LIMIT $2",
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(notifications, None))
    }

    async fn find_by_user_and_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        pagination: Pagination,
    ) -> Result<crate::models::Page<Notification>> {
        let limit = pagination.resolved_limit();
        let notifications = sqlx::query_as::<_, Notification>(
            "SELECT id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at
             FROM notifications
             WHERE user_id = $1 AND organization_id = $2
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(user_id)
        .bind(organization_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(notifications, None))
    }

    async fn create(&self, notification: Notification) -> Result<Option<Notification>> {
        let created = sqlx::query_as::<_, Notification>(
            "INSERT INTO notifications (id, organization_id, user_id, event_type, target_id, target_url)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (user_id, event_type, target_id) WHERE is_read = false DO NOTHING
             RETURNING id, organization_id, user_id, event_type, target_id, target_url, is_read, created_at, updated_at",
        )
        .bind(notification.id)
        .bind(notification.organization_id)
        .bind(notification.user_id)
        .bind(notification.event_type)
        .bind(notification.target_id)
        .bind(&notification.target_url)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    async fn has_unread_for_target(
        &self,
        user_id: Uuid,
        event_type: crate::models::NotificationType,
        target_id: Uuid,
    ) -> Result<bool> {
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(
                SELECT 1
                FROM notifications
                WHERE user_id = $1
                  AND event_type = $2
                  AND target_id = $3
                  AND is_read = false
            )",
        )
        .bind(user_id)
        .bind(event_type)
        .bind(target_id)
        .fetch_one(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(exists)
    }

    async fn mark_as_read(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE notifications SET is_read = true WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::NotificationNotFound(id.to_string()));
        }
        Ok(())
    }

    async fn mark_all_as_read(&self, user_id: Uuid) -> Result<()> {
        let _ = sqlx::query("UPDATE notifications SET is_read = true WHERE user_id = $1")
            .bind(user_id)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        Ok(())
    }

    async fn mark_all_as_read_in_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> Result<()> {
        let _ = sqlx::query(
            "UPDATE notifications
             SET is_read = true, updated_at = NOW()
             WHERE user_id = $1 AND organization_id = $2 AND is_read = false",
        )
        .bind(user_id)
        .bind(organization_id)
        .execute(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(())
    }

    async fn delete_old(&self, older_than: chrono::DateTime<Utc>) -> Result<usize> {
        let result = sqlx::query("DELETE FROM notifications WHERE created_at < $1")
            .bind(older_than)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        Ok(usize::try_from(result.rows_affected())
            .unwrap_or_else(|_| usize::try_from(result.rows_affected()).unwrap_or(0)))
    }
}
