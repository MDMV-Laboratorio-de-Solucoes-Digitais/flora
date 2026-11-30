//! Tenant-scoped database transactions for row-level security (RLS).
//!
//! Every tenant write must run inside a [`TenantTx`]. Its first statement binds
//! the organization to the transaction-local GUC `app.current_organization_id`,
//! so the value cannot leak to another request or pooled connection. The value
//! is always set through `set_config(..., true)`; session-scoped or permissive
//! fallbacks are deliberately not used.
//!
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::{Error, Result};

/// Statement that binds the tenant to the current transaction only.
const SET_ORGANIZATION: &str = "SELECT set_config('app.current_organization_id', $1, true)";

/// Binds `org_id` to the transaction-local GUC.
async fn bind_tenant(tx: &mut Transaction<'_, Postgres>, org_id: Uuid) -> Result<()> {
    let _ = sqlx::query(SET_ORGANIZATION)
        .bind(org_id.to_string())
        .execute(&mut **tx)
        .await
        .map_err(Error::from_sqlx)?;
    Ok(())
}

/// A transaction whose tenant GUC was bound before any other statement.
///
/// The `'a` lifetime is the lifetime of the pool borrow used by [`begin_tenant`];
/// it is carried by the inner sqlx transaction and never extended by this wrapper.
#[derive(Debug)]
pub struct TenantTx<'a> {
    tx: Transaction<'a, Postgres>,
    org_id: Uuid,
}

/// Opens a transaction and binds `org_id` as its first statement.
///
/// # Errors
///
/// Returns an error if the transaction cannot be opened or the tenant GUC
/// cannot be set.
pub async fn begin_tenant(pool: &PgPool, org_id: Uuid) -> Result<TenantTx<'_>> {
    let mut tx = pool.begin().await.map_err(Error::from_sqlx)?;
    bind_tenant(&mut tx, org_id).await?;
    Ok(TenantTx { tx, org_id })
}

impl TenantTx<'_> {
    /// Returns the executor for this same transaction, for tenant repositories.
    ///
    /// All statements issued through it share the transaction and its GUC.
    pub fn executor(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    /// Re-binds the tenant GUC before the transaction is committed.
    ///
    /// # Errors
    ///
    /// Returns an error if the tenant GUC cannot be set again.
    pub async fn reassert(&mut self) -> Result<()> {
        let org_id = self.org_id;
        bind_tenant(&mut self.tx, org_id).await
    }

    /// Commits the transaction.
    ///
    /// # Errors
    ///
    /// Returns an error if the database rejects the commit.
    pub async fn commit(self) -> Result<()> {
        self.tx.commit().await.map_err(Error::from_sqlx)
    }

    /// Rolls the transaction back.
    ///
    /// # Errors
    ///
    /// Returns an error if the database rejects the rollback.
    pub async fn rollback(self) -> Result<()> {
        self.tx.rollback().await.map_err(Error::from_sqlx)
    }
}
