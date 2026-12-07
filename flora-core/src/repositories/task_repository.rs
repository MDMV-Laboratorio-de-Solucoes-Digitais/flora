//! Task repository implementation using `PostgreSQL` + sqlx.

use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::{Membership, Notification, Pagination, Task, TaskStatus};
use crate::traits::TaskRepository;

/// `PostgreSQL` implementation of the `TaskRepository` trait.
#[derive(Debug)]
pub struct PgTaskRepository {
    pool: PgPool,
}

impl PgTaskRepository {
    /// Creates a new `PgTaskRepository`.
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Finds a task through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_id_in_tx(executor: &mut PgConnection, id: Uuid) -> Result<Option<Task>> {
        let task = sqlx::query_as::<_, Task>(
            "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                    title, description, status, is_deleted, created_at, updated_at
             FROM tasks
             WHERE id = $1 AND NOT is_deleted",
        )
        .bind(id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(task)
    }

    /// Lists every active task of one workspace for export, without pagination.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn list_all_for_export_in_tx(
        executor: &mut PgConnection,
        organization_id: Uuid,
        workspace_id: Uuid,
    ) -> Result<Vec<Task>> {
        let tasks = sqlx::query_as::<_, Task>(
            "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                    title, description, status, is_deleted, created_at, updated_at
             FROM tasks
             WHERE organization_id = $1 AND workspace_id = $2 AND is_deleted = false
             ORDER BY created_at ASC, id ASC",
        )
        .bind(organization_id)
        .bind(workspace_id)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(tasks)
    }

    /// Lists workspace tasks through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_workspace_id_in_tx(
        executor: &mut PgConnection,
        workspace_id: Uuid,
        pagination: &Pagination,
        status: Option<TaskStatus>,
        assignee_id: Option<Uuid>,
    ) -> Result<crate::models::Page<Task>> {
        let limit = pagination.resolved_limit();

        let tasks = match (status, assignee_id) {
            (None, None) => {
                sqlx::query_as::<_, Task>(
                    "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                            title, description, status, is_deleted, created_at, updated_at
                     FROM tasks
                     WHERE workspace_id = $1 AND is_deleted = false
                     ORDER BY created_at DESC
                     LIMIT $2",
                )
                .bind(workspace_id)
                .bind(limit)
                .fetch_all(&mut *executor)
                .await
            }
            (Some(s), None) => {
                sqlx::query_as::<_, Task>(
                    "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                            title, description, status, is_deleted, created_at, updated_at
                     FROM tasks
                     WHERE workspace_id = $1 AND status = $2 AND is_deleted = false
                     ORDER BY created_at DESC
                     LIMIT $3",
                )
                .bind(workspace_id)
                .bind(s.to_string())
                .bind(limit)
                .fetch_all(&mut *executor)
                .await
            }
            (None, Some(a)) => {
                sqlx::query_as::<_, Task>(
                    "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                            title, description, status, is_deleted, created_at, updated_at
                     FROM tasks
                     WHERE workspace_id = $1 AND assignee_id = $2 AND is_deleted = false
                     ORDER BY created_at DESC
                     LIMIT $3",
                )
                .bind(workspace_id)
                .bind(a)
                .bind(limit)
                .fetch_all(&mut *executor)
                .await
            }
            (Some(s), Some(a)) => {
                sqlx::query_as::<_, Task>(
                    "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                            title, description, status, is_deleted, created_at, updated_at
                     FROM tasks
                     WHERE workspace_id = $1 AND status = $2 AND assignee_id = $3 AND is_deleted = false
                     ORDER BY created_at DESC
                     LIMIT $4",
                )
                .bind(workspace_id)
                .bind(s.to_string())
                .bind(a)
                .bind(limit)
                .fetch_all(&mut *executor)
                .await
            }
        }
        .map_err(Error::from_sqlx)?;

        Ok(crate::models::Page::new(tasks, None))
    }

    /// Lists tasks assigned to a user through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_assignee_id_in_tx(
        executor: &mut PgConnection,
        organization_id: Uuid,
        assignee_id: Uuid,
        pagination: &Pagination,
    ) -> Result<crate::models::Page<Task>> {
        let limit = pagination.resolved_limit();
        let tasks = sqlx::query_as::<_, Task>(
            "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                    title, description, status, is_deleted, created_at, updated_at
             FROM tasks
             WHERE organization_id = $1 AND assignee_id = $2 AND is_deleted = false
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(organization_id)
        .bind(assignee_id)
        .bind(limit)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(tasks, None))
    }

    /// Creates a task through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert fails.
    pub async fn create_in_tx(executor: &mut PgConnection, task: &Task) -> Result<Task> {
        let created = sqlx::query_as::<_, Task>(
            "INSERT INTO tasks (id, workspace_id, organization_id, creator_id, assignee_id,
                                 title, description, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             RETURNING id, workspace_id, organization_id, creator_id, assignee_id,
                       title, description, status, is_deleted, created_at, updated_at",
        )
        .bind(task.id)
        .bind(task.workspace_id)
        .bind(task.organization_id)
        .bind(task.creator_id)
        .bind(task.assignee_id)
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.status)
        .fetch_one(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    /// Updates a task through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails or the task does not exist.
    pub async fn update_in_tx(executor: &mut PgConnection, id: Uuid, task: &Task) -> Result<Task> {
        let updated = sqlx::query_as::<_, Task>(
            "UPDATE tasks
             SET workspace_id = $2, organization_id = $3, creator_id = $4, assignee_id = $5,
                 title = $6, description = $7, status = $8
             WHERE id = $1
             RETURNING id, workspace_id, organization_id, creator_id, assignee_id,
                       title, description, status, is_deleted, created_at, updated_at",
        )
        .bind(id)
        .bind(task.workspace_id)
        .bind(task.organization_id)
        .bind(task.creator_id)
        .bind(task.assignee_id)
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.status)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::TaskNotFound(id.to_string()))?;
        Ok(updated)
    }

    /// Soft-deletes a task through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails or the task does not exist.
    pub async fn soft_delete_in_tx(executor: &mut PgConnection, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE tasks SET is_deleted = true WHERE id = $1")
            .bind(id)
            .execute(&mut *executor)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::TaskNotFound(id.to_string()));
        }
        Ok(())
    }

    /// Restores a task through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails or the task does not exist.
    pub async fn restore_in_tx(executor: &mut PgConnection, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE tasks SET is_deleted = false WHERE id = $1")
            .bind(id)
            .execute(&mut *executor)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::TaskNotFound(id.to_string()));
        }
        Ok(())
    }

    /// Purges old tasks through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the delete fails.
    pub async fn purge_old_in_tx(
        executor: &mut PgConnection,
        older_than: chrono::DateTime<chrono::Utc>,
    ) -> Result<usize> {
        let result = sqlx::query("DELETE FROM tasks WHERE is_deleted = true AND updated_at < $1")
            .bind(older_than)
            .execute(&mut *executor)
            .await
            .map_err(Error::from_sqlx)?;
        Ok(usize::try_from(result.rows_affected()).unwrap_or(0))
    }

    /// Checks membership inside the tenant transaction (task-flow BOLA guard).
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_membership_in_tx(
        executor: &mut PgConnection,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> Result<Option<Membership>> {
        let membership = sqlx::query_as::<_, Membership>(
            "SELECT user_id, organization_id, role_id, joined_at, metadata
             FROM memberships
             WHERE user_id = $1 AND organization_id = $2",
        )
        .bind(user_id)
        .bind(organization_id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(membership)
    }

    /// Inserts an assignment notification inside the tenant transaction.
    ///
    /// Conflict suppression is not an error; the optional result mirrors
    /// `PgNotificationRepository::create`.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert fails.
    pub async fn create_notification_in_tx(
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
impl TaskRepository for PgTaskRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Task>> {
        let task = sqlx::query_as::<_, Task>(
            "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                    title, description, status, is_deleted, created_at, updated_at
             FROM tasks
             WHERE id = $1 AND NOT is_deleted",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(task)
    }

    async fn find_by_workspace_id(
        &self,
        workspace_id: Uuid,
        pagination: Pagination,
        status: Option<TaskStatus>,
        assignee_id: Option<Uuid>,
    ) -> Result<crate::models::Page<Task>> {
        let limit = pagination.resolved_limit();

        let tasks = match (status, assignee_id) {
            (None, None) => {
                sqlx::query_as::<_, Task>(
                    "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                            title, description, status, is_deleted, created_at, updated_at
                     FROM tasks
                     WHERE workspace_id = $1 AND is_deleted = false
                     ORDER BY created_at DESC
                     LIMIT $2",
                )
                .bind(workspace_id)
                .bind(limit)
                .fetch_all(&self.pool)
                .await
            }
            (Some(s), None) => {
                sqlx::query_as::<_, Task>(
                    "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                            title, description, status, is_deleted, created_at, updated_at
                     FROM tasks
                     WHERE workspace_id = $1 AND status = $2 AND is_deleted = false
                     ORDER BY created_at DESC
                     LIMIT $3",
                )
                .bind(workspace_id)
                .bind(s.to_string())
                .bind(limit)
                .fetch_all(&self.pool)
                .await
            }
            (None, Some(a)) => {
                sqlx::query_as::<_, Task>(
                    "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                            title, description, status, is_deleted, created_at, updated_at
                     FROM tasks
                     WHERE workspace_id = $1 AND assignee_id = $2 AND is_deleted = false
                     ORDER BY created_at DESC
                     LIMIT $3",
                )
                .bind(workspace_id)
                .bind(a)
                .bind(limit)
                .fetch_all(&self.pool)
                .await
            }
            (Some(s), Some(a)) => {
                sqlx::query_as::<_, Task>(
                    "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                            title, description, status, is_deleted, created_at, updated_at
                     FROM tasks
                     WHERE workspace_id = $1 AND status = $2 AND assignee_id = $3 AND is_deleted = false
                     ORDER BY created_at DESC
                     LIMIT $4",
                )
                .bind(workspace_id)
                .bind(s.to_string())
                .bind(a)
                .bind(limit)
                .fetch_all(&self.pool)
                .await
            }
        }
        .map_err(Error::from_sqlx)?;

        Ok(crate::models::Page::new(tasks, None))
    }

    async fn find_by_assignee_id(
        &self,
        assignee_id: Uuid,
        pagination: Pagination,
    ) -> Result<crate::models::Page<Task>> {
        let limit = pagination.resolved_limit();
        let tasks = sqlx::query_as::<_, Task>(
            "SELECT id, workspace_id, organization_id, creator_id, assignee_id,
                    title, description, status, is_deleted, created_at, updated_at
             FROM tasks
             WHERE assignee_id = $1 AND is_deleted = false
             ORDER BY created_at DESC
             LIMIT $2",
        )
        .bind(assignee_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(crate::models::Page::new(tasks, None))
    }

    async fn create(&self, task: Task) -> Result<Task> {
        let created = sqlx::query_as::<_, Task>(
            "INSERT INTO tasks (id, workspace_id, organization_id, creator_id, assignee_id,
                                 title, description, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             RETURNING id, workspace_id, organization_id, creator_id, assignee_id,
                       title, description, status, is_deleted, created_at, updated_at",
        )
        .bind(task.id)
        .bind(task.workspace_id)
        .bind(task.organization_id)
        .bind(task.creator_id)
        .bind(task.assignee_id)
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.status)
        .fetch_one(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    async fn update(&self, id: Uuid, task: Task) -> Result<Task> {
        let updated = sqlx::query_as::<_, Task>(
            "UPDATE tasks
             SET workspace_id = $2, organization_id = $3, creator_id = $4, assignee_id = $5,
                 title = $6, description = $7, status = $8
             WHERE id = $1
             RETURNING id, workspace_id, organization_id, creator_id, assignee_id,
                       title, description, status, is_deleted, created_at, updated_at",
        )
        .bind(id)
        .bind(task.workspace_id)
        .bind(task.organization_id)
        .bind(task.creator_id)
        .bind(task.assignee_id)
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.status)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::TaskNotFound(id.to_string()))?;
        Ok(updated)
    }

    async fn soft_delete(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE tasks SET is_deleted = true WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::TaskNotFound(id.to_string()));
        }
        Ok(())
    }

    async fn restore(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE tasks SET is_deleted = false WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::TaskNotFound(id.to_string()));
        }
        Ok(())
    }

    async fn purge_old(&self, older_than: chrono::DateTime<chrono::Utc>) -> Result<usize> {
        let result = sqlx::query("DELETE FROM tasks WHERE is_deleted = true AND updated_at < $1")
            .bind(older_than)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        Ok(usize::try_from(result.rows_affected()).unwrap_or(0))
    }
}
