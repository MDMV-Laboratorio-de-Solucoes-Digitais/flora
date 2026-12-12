//! Membership repository implementation using `PostgreSQL` + sqlx.

use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::Membership;
use crate::traits::MembershipRepository;

/// `PostgreSQL` implementation of the `MembershipRepository` trait.
#[derive(Debug)]
pub struct PgMembershipRepository {
    pool: PgPool,
}

impl PgMembershipRepository {
    /// Creates a new `PgMembershipRepository`.
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    /// Finds a membership through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_user_and_organization_in_tx(
        &self,
        conn: &mut PgConnection,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> Result<Option<Membership>> {
        tracing::trace!(
            user_id = %user_id,
            organization_id = %organization_id,
            repository = ?self,
            "membership lookup in tenant transaction"
        );
        let membership = sqlx::query_as::<_, Membership>(
            "SELECT user_id, organization_id, role_id, joined_at, metadata
             FROM memberships
             WHERE user_id = $1 AND organization_id = $2",
        )
        .bind(user_id)
        .bind(organization_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(membership)
    }

    /// Lists memberships for an organization through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_by_organization_id_in_tx(
        &self,
        conn: &mut PgConnection,
        organization_id: Uuid,
    ) -> Result<Vec<Membership>> {
        let memberships = sqlx::query_as::<_, Membership>(
            "SELECT user_id, organization_id, role_id, joined_at, metadata
             FROM memberships
             WHERE organization_id = $1",
        )
        .bind(organization_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(memberships)
    }

    /// Creates a membership through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert fails.
    pub async fn create_in_tx(
        &self,
        conn: &mut PgConnection,
        membership: Membership,
    ) -> Result<Membership> {
        let created = sqlx::query_as::<_, Membership>(
            "INSERT INTO memberships (user_id, organization_id, role_id, metadata)
             VALUES ($1, $2, $3, $4)
             RETURNING user_id, organization_id, role_id, joined_at, metadata",
        )
        .bind(membership.user_id)
        .bind(membership.organization_id)
        .bind(membership.role_id)
        .bind(&membership.metadata)
        .fetch_one(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    /// Updates a member's role through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the membership does not exist or the update fails.
    pub async fn update_role_in_tx(
        &self,
        conn: &mut PgConnection,
        user_id: Uuid,
        organization_id: Uuid,
        role_id: Uuid,
    ) -> Result<Membership> {
        let updated = sqlx::query_as::<_, Membership>(
            "UPDATE memberships
             SET role_id = $3
             WHERE user_id = $1 AND organization_id = $2
             RETURNING user_id, organization_id, role_id, joined_at, metadata",
        )
        .bind(user_id)
        .bind(organization_id)
        .bind(role_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        updated.ok_or(Error::MembershipNotFound)
    }

    /// Deletes a membership matching a specific role through an already tenant-bound
    /// transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the delete fails.
    pub async fn delete_with_role_in_tx(
        &self,
        conn: &mut PgConnection,
        user_id: Uuid,
        organization_id: Uuid,
        role_id: Uuid,
    ) -> Result<bool> {
        let result = sqlx::query(
            "DELETE FROM memberships WHERE user_id = $1 AND organization_id = $2 AND role_id = $3",
        )
        .bind(user_id)
        .bind(organization_id)
        .bind(role_id)
        .execute(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(result.rows_affected() > 0)
    }

    /// Deletes a membership through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the membership does not exist or the delete fails.
    pub async fn delete_in_tx(
        &self,
        conn: &mut PgConnection,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> Result<()> {
        let result =
            sqlx::query("DELETE FROM memberships WHERE user_id = $1 AND organization_id = $2")
                .bind(user_id)
                .bind(organization_id)
                .execute(&mut *conn)
                .await
                .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::MembershipNotFound);
        }
        Ok(())
    }
}

#[async_trait]
impl MembershipRepository for PgMembershipRepository {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Vec<Membership>> {
        // Pre-tenant lookup via SECURITY DEFINER function (spec 213).
        let memberships = sqlx::query_as::<_, Membership>(
            "SELECT user_id, organization_id, role_id, joined_at, metadata
             FROM flora_lookup_memberships_by_user($1)",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(memberships)
    }

    async fn find_by_organization_id(&self, organization_id: Uuid) -> Result<Vec<Membership>> {
        let memberships = sqlx::query_as::<_, Membership>(
            "SELECT user_id, organization_id, role_id, joined_at, metadata
             FROM memberships
             WHERE organization_id = $1",
        )
        .bind(organization_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(memberships)
    }

    async fn find_by_user_and_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> Result<Option<Membership>> {
        // Pre-tenant lookup via SECURITY DEFINER function (spec 213).
        let membership = sqlx::query_as::<_, Membership>(
            "SELECT user_id, organization_id, role_id, joined_at, metadata
             FROM flora_lookup_membership($1, $2)",
        )
        .bind(user_id)
        .bind(organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(membership)
    }

    async fn create(&self, membership: Membership) -> Result<Membership> {
        let created = sqlx::query_as::<_, Membership>(
            "INSERT INTO memberships (user_id, organization_id, role_id, metadata)
             VALUES ($1, $2, $3, $4)
             RETURNING user_id, organization_id, role_id, joined_at, metadata",
        )
        .bind(membership.user_id)
        .bind(membership.organization_id)
        .bind(membership.role_id)
        .bind(&membership.metadata)
        .fetch_one(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    async fn update_role(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        role_id: Uuid,
    ) -> Result<Membership> {
        let updated = sqlx::query_as::<_, Membership>(
            "UPDATE memberships
             SET role_id = $3
             WHERE user_id = $1 AND organization_id = $2
             RETURNING user_id, organization_id, role_id, joined_at, metadata",
        )
        .bind(user_id)
        .bind(organization_id)
        .bind(role_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        updated.ok_or(Error::MembershipNotFound)
    }

    async fn delete_with_role(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        role_id: Uuid,
    ) -> Result<bool> {
        let result = sqlx::query(
            "DELETE FROM memberships WHERE user_id = $1 AND organization_id = $2 AND role_id = $3",
        )
        .bind(user_id)
        .bind(organization_id)
        .bind(role_id)
        .execute(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(result.rows_affected() > 0)
    }

    async fn delete(&self, user_id: Uuid, organization_id: Uuid) -> Result<()> {
        let result =
            sqlx::query("DELETE FROM memberships WHERE user_id = $1 AND organization_id = $2")
                .bind(user_id)
                .bind(organization_id)
                .execute(&self.pool)
                .await
                .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::MembershipNotFound);
        }
        Ok(())
    }
}
