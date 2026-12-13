//! Session repository implementation using `PostgreSQL` + sqlx.

use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::Session;
use crate::rls::begin_tenant;
use crate::traits::SessionRepository;

/// `PostgreSQL` implementation of the `SessionRepository` trait.
#[derive(Debug)]
pub struct PgSessionRepository {
    pool: PgPool,
}

impl PgSessionRepository {
    /// Creates a new `PgSessionRepository`.
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Creates a session through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert fails.
    pub async fn create_in_tx(&self, conn: &mut PgConnection, session: Session) -> Result<Session> {
        let created = sqlx::query_as::<_, Session>(
            "INSERT INTO sessions (id, user_id, organization_id, jti, refresh_token_id,
                                   id_token_hint, client_ip, user_agent, expires_at,
                                   last_activity_at, is_active)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
             RETURNING id, user_id, organization_id, jti, refresh_token_id, id_token_hint,
                       client_ip, user_agent, expires_at, last_activity_at, is_active,
                       created_at, updated_at",
        )
        .bind(session.id)
        .bind(session.user_id)
        .bind(session.organization_id)
        .bind(&session.jti)
        .bind(session.refresh_token_id)
        .bind(&session.id_token_hint)
        .bind(&session.client_ip)
        .bind(&session.user_agent)
        .bind(session.expires_at)
        .bind(session.last_activity_at)
        .bind(session.is_active)
        .fetch_one(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(created)
    }

    /// Revokes all active sessions for a user within an organization through
    /// an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails.
    pub async fn revoke_for_user_and_organization_in_tx(
        &self,
        conn: &mut PgConnection,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> Result<()> {
        let _ = sqlx::query(
            "UPDATE sessions SET is_active = false WHERE user_id = $1 AND organization_id = $2",
        )
        .bind(user_id)
        .bind(organization_id)
        .execute(&mut *conn)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(())
    }
}

#[async_trait]
impl SessionRepository for PgSessionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Session>> {
        let session = sqlx::query_as::<_, Session>(
            "SELECT id, user_id, organization_id, jti, refresh_token_id, id_token_hint,
                    client_ip, user_agent, expires_at, last_activity_at, is_active, created_at,
                    updated_at
             FROM sessions
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(session)
    }

    async fn find_by_jti(&self, jti: &str) -> Result<Option<Session>> {
        // Pre-tenant lookup via SECURITY DEFINER function (spec 213): safe
        // under FORCE RLS with no tenant GUC once the pool flips to flora_app.
        let session = sqlx::query_as::<_, Session>(
            "SELECT id, user_id, organization_id, jti, refresh_token_id, id_token_hint,
                    client_ip, user_agent, expires_at, last_activity_at, is_active, created_at,
                    updated_at
             FROM flora_lookup_session_by_jti($1)",
        )
        .bind(jti)
        .fetch_optional(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(session)
    }

    async fn find_active_by_user_id(&self, user_id: Uuid) -> Result<Vec<Session>> {
        let sessions = sqlx::query_as::<_, Session>(
            "SELECT id, user_id, organization_id, jti, refresh_token_id, id_token_hint,
                    client_ip, user_agent, expires_at, last_activity_at, is_active, created_at,
                    updated_at
             FROM sessions
             WHERE user_id = $1 AND is_active = true AND expires_at > NOW()",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(sessions)
    }

    async fn create(&self, session: Session) -> Result<Session> {
        // Insert inside a tenant transaction bound to the session's own
        // organization: preselection sessions carry the nil org, whose bound
        // GUC admits exactly nil-org rows under FORCE RLS (spec 214). Under
        // the legacy bypass pool this is behavior-identical.
        let organization_id = session.organization_id;
        let mut tx = begin_tenant(&self.pool, organization_id).await?;
        let created = self.create_in_tx(tx.executor(), session).await?;
        tx.commit().await?;
        Ok(created)
    }

    async fn update_last_activity(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE sessions SET last_activity_at = NOW() WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::Database("session not found".to_owned()));
        }
        Ok(())
    }

    async fn revoke(&self, id: Uuid) -> Result<()> {
        // Pre-tenant revocation via SECURITY DEFINER function (spec 214):
        // safe under FORCE RLS with no tenant GUC once the pool flips.
        let revoked: bool = sqlx::query_scalar("SELECT flora_revoke_session_by_id($1)")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        if !revoked {
            return Err(Error::Database("session not found".to_owned()));
        }
        Ok(())
    }

    async fn revoke_by_jti(&self, jti: &str) -> Result<bool> {
        // Compose the definer lookups (spec 214): resolve the session via
        // the secdef lookup, then revoke by id via its definer function.
        // Works with no tenant GUC under FORCE RLS at any preselection.
        let Some(session) = self.find_by_jti(jti).await? else {
            return Ok(false);
        };
        self.revoke(session.id).await?;
        Ok(true)
    }

    async fn revoke_all_for_user(&self, user_id: Uuid) -> Result<()> {
        let _ = sqlx::query("UPDATE sessions SET is_active = false WHERE user_id = $1")
            .bind(user_id)
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        Ok(())
    }

    async fn revoke_all_for_user_except_jti(&self, user_id: Uuid, except_jti: &str) -> Result<u64> {
        // Cross-tenant revocation via SECURITY DEFINER function (spec 214):
        // the user's sessions may span the nil preselection tenant and
        // several organizations, none of which a single GUC can cover.
        let revoked: i64 =
            sqlx::query_scalar("SELECT flora_revoke_sessions_for_user_except($1, $2)")
                .bind(user_id)
                .bind(except_jti)
                .fetch_one(&self.pool)
                .await
                .map_err(Error::from_sqlx)?;
        Ok(u64::try_from(revoked).unwrap_or(0))
    }

    async fn revoke_for_user_and_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> Result<()> {
        let _ = sqlx::query(
            "UPDATE sessions SET is_active = false WHERE user_id = $1 AND organization_id = $2",
        )
        .bind(user_id)
        .bind(organization_id)
        .execute(&self.pool)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(())
    }

    async fn clean_expired(&self) -> Result<usize> {
        let result = sqlx::query("DELETE FROM sessions WHERE expires_at < NOW()")
            .execute(&self.pool)
            .await
            .map_err(Error::from_sqlx)?;
        Ok(usize::try_from(result.rows_affected())
            .unwrap_or_else(|_| usize::try_from(result.rows_affected()).unwrap_or(0)))
    }
}
