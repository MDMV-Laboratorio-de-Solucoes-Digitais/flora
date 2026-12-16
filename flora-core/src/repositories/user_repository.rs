//! User repository implementation using `PostgreSQL` + sqlx.

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::{UpdateUserInput, User};
use crate::traits::UserRepository;

/// `PostgreSQL` implementation of the `UserRepository` trait.
#[derive(Debug)]
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    /// Creates a new `PgUserRepository`.
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Finds a user by email through an existing transaction executor.
    ///
    /// Goes through the SECURITY DEFINER lookup (spec 213) so a
    /// pre-membership user (e.g. OIDC JIT-provisioned) stays visible inside
    /// a tenant transaction under FORCE RLS: the membership-based
    /// restrictive policy on `users` would hide rows whose user has no
    /// membership in the bound organization yet. The definer variant
    /// never returns `password_hash` (always NULL here); callers
    /// (add-member flows) must not rely on it.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_email_in_tx(
        &self,
        conn: &mut PgConnection,
        email: &str,
    ) -> Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM flora_lookup_user_by_email($1)",
        )
        .bind(email.to_lowercase())
        .fetch_optional(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(user)
    }

    /// Finds a user by id through an existing transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_id_in_tx(
        &self,
        conn: &mut PgConnection,
        id: Uuid,
    ) -> Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM users
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(user)
    }

    /// Finds users by a slice of ids through an existing transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_ids_in_tx(
        &self,
        conn: &mut PgConnection,
        ids: &[Uuid],
    ) -> Result<Vec<User>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let users = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM users
             WHERE id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(users)
    }

    /// Finds users by id that are members of `organization_id` through an
    /// existing transaction executor.
    ///
    /// Ids without a membership in `organization_id` are omitted, so a sender
    /// from another organization never leaks its public profile.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_member_users_in_tx(
        &self,
        conn: &mut PgConnection,
        organization_id: Uuid,
        ids: &[Uuid],
    ) -> Result<Vec<User>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let users = sqlx::query_as::<_, User>(
            "SELECT u.id, u.email, u.oidc_subject, u.password_hash, u.password_updated_at, u.must_change_password,
                    u.display_name, u.avatar_url, u.profile, u.is_active, u.created_at,
                    u.updated_at
             FROM users u
             JOIN memberships m ON m.user_id = u.id
             WHERE m.organization_id = $1 AND u.id = ANY($2)",
        )
        .bind(organization_id)
        .bind(ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(users)
    }

    /// Resolves display names for users that belong to an organization.
    ///
    /// Ids without a membership in `organization_id` are omitted, so an
    /// assignee from another organization never leaks its display name.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_member_names_in_tx(
        &self,
        conn: &mut PgConnection,
        organization_id: Uuid,
        ids: &[Uuid],
    ) -> Result<HashMap<Uuid, String>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = sqlx::query_as::<_, (Uuid, String)>(
            "SELECT u.id, u.display_name
             FROM users u
             JOIN memberships m ON m.user_id = u.id
             WHERE m.organization_id = $1 AND u.id = ANY($2)",
        )
        .bind(organization_id)
        .bind(ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(rows.into_iter().collect())
    }

    /// Creates a user through an existing transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert fails.
    pub async fn create_in_tx(&self, conn: &mut PgConnection, user: User) -> Result<User> {
        // Insert via the SECURITY DEFINER function so tenant-scoped
        // provisioning works under FORCE RLS before the membership exists
        // (the membership-based WITH CHECK on `users` rejects a pool-direct
        // INSERT for a user with no membership yet). Still runs on the
        // caller's transaction, so user + membership stay atomic.
        let created = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM flora_insert_user($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(user.id)
        .bind(&user.email)
        .bind(&user.oidc_subject)
        .bind(&user.password_hash)
        .bind(user.password_updated_at)
        .bind(user.must_change_password)
        .bind(&user.display_name)
        .bind(&user.avatar_url)
        .bind(&user.profile)
        .bind(user.is_active)
        .fetch_one(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>> {
        // Pre-tenant lookup via SECURITY DEFINER function (spec 213): the
        // no-secret variant never returns password_hash (always NULL here).
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM flora_lookup_user_by_email($1)",
        )
        .bind(email.to_lowercase())
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(user)
    }

    async fn find_by_oidc_subject(&self, subject: &str) -> Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM flora_lookup_user_by_oidc_subject($1)",
        )
        .bind(subject)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(user)
    }

    async fn find_for_password_auth_by_email(&self, email: &str) -> Result<Option<User>> {
        // Only password-login may call this: it returns the full row including
        // password_hash via the dedicated definer function (spec 213).
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM flora_lookup_user_for_password_auth($1)",
        )
        .bind(email.to_lowercase())
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(user)
    }

    async fn find_by_id_for_password_auth(&self, id: Uuid) -> Result<Option<User>> {
        // Only the password-change path may call this: full row including
        // password_hash via the dedicated definer function (spec 214).
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM flora_lookup_user_by_id_for_password_auth($1)",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(user)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM users
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(user)
    }

    async fn find_by_ids(&self, ids: &[Uuid]) -> Result<Vec<User>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let users = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM users
             WHERE id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(users)
    }

    async fn create(&self, user: User) -> Result<User> {
        // Pre-tenant insert via SECURITY DEFINER function: the only caller
        // is OIDC JIT provisioning (resolve_oidc_user), where the new user
        // has no membership yet and the FORCE RLS WITH CHECK on `users`
        // (membership-based restrictive policy) rejects a pool-direct
        // INSERT under flora_app. Tenant-scoped creation uses create_in_tx.
        let created = sqlx::query_as::<_, User>(
            "SELECT id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                    display_name, avatar_url, profile, is_active, created_at, updated_at
             FROM flora_insert_user($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(user.id)
        .bind(&user.email)
        .bind(&user.oidc_subject)
        .bind(&user.password_hash)
        .bind(user.password_updated_at)
        .bind(user.must_change_password)
        .bind(&user.display_name)
        .bind(&user.avatar_url)
        .bind(&user.profile)
        .bind(user.is_active)
        .fetch_one(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    async fn set_password_hash_if_absent(
        &self,
        id: Uuid,
        password_hash: &str,
        updated_at: DateTime<Utc>,
    ) -> Result<bool> {
        let result = sqlx::query(
            "UPDATE users SET password_hash = $2, password_updated_at = $3
             WHERE id = $1 AND password_hash IS NULL",
        )
        .bind(id)
        .bind(password_hash)
        .bind(updated_at)
        .execute(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(result.rows_affected() > 0)
    }

    async fn replace_password_hash(
        &self,
        id: Uuid,
        expected_current_hash: &str,
        password_hash: &str,
        updated_at: DateTime<Utc>,
    ) -> Result<bool> {
        let result = sqlx::query(
            "UPDATE users
             SET password_hash = $2, password_updated_at = $3, must_change_password = false
             WHERE id = $1 AND password_hash = $4",
        )
        .bind(id)
        .bind(password_hash)
        .bind(updated_at)
        .bind(expected_current_hash)
        .execute(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(result.rows_affected() > 0)
    }

    async fn replace_password_hash_via_definer(
        &self,
        id: Uuid,
        expected_current_hash: &str,
        password_hash: &str,
        updated_at: DateTime<Utc>,
    ) -> Result<bool> {
        // CAS via SECURITY DEFINER function (spec 214): callable with no
        // tenant GUC under FORCE RLS, unlike the pool-direct update above.
        let replaced: bool =
            sqlx::query_scalar("SELECT flora_replace_password_hash($1, $2, $3, $4)")
                .bind(id)
                .bind(expected_current_hash)
                .bind(password_hash)
                .bind(updated_at)
                .fetch_one(&self.pool)
                .await
                .map_err(Error::from_sqlx)?;
        Ok(replaced)
    }

    async fn set_oidc_subject_if_absent(
        &self,
        id: Uuid,
        oidc_subject: &str,
        updated_at: DateTime<Utc>,
    ) -> Result<bool> {
        // CAS via SECURITY DEFINER function: callable with no tenant GUC
        // under FORCE RLS, unlike the pool-direct update (which sees zero
        // rows for a pre-membership user under flora_app).
        let bound: bool = sqlx::query_scalar("SELECT flora_bind_oidc_subject($1, $2, $3)")
            .bind(id)
            .bind(oidc_subject)
            .bind(updated_at)
            .fetch_one(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        Ok(bound)
    }

    async fn update(&self, id: Uuid, updates: UpdateUserInput) -> Result<User> {
        let user = sqlx::query_as::<_, User>(
            "UPDATE users
             SET display_name = COALESCE($2, display_name),
                 avatar_url = COALESCE($3, avatar_url)
             WHERE id = $1 AND is_active = true
             RETURNING id, email, oidc_subject, password_hash, password_updated_at, must_change_password,
                       display_name, avatar_url, profile, is_active, created_at, updated_at",
        )
        .bind(id)
        .bind(updates.display_name)
        .bind(updates.avatar_url)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::UserNotFound(id.to_string()))?;
        Ok(user)
    }

    async fn deactivate(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE users SET is_active = false WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::UserNotFound(id.to_string()));
        }
        Ok(())
    }
}
