//! Holdout: RLS must be real defense in depth, not an inert switch.
//!
//! Contract source: `zitadel-iam` decision Z08 and evidence 14 §8.4 (FORCE RLS,
//! `NOBYPASSRLS` application role, policy keyed on the transaction GUC).

use flora_core::models::{Permission, Task, Workspace};
use flora_core::repositories::{PgTaskRepository, PgWorkspaceRepository};
use flora_core::traits::{TaskRepository, WorkspaceRepository};
use uuid::Uuid;

use super::support::{db_state, seed_tenant};

/// Tenant tables must enforce a `FORCE ROW LEVEL SECURITY` policy for a
/// non-owner `NOBYPASSRLS` role, and the GUC must select exactly one tenant.
#[tokio::test]
#[ignore = "holdout + requires Postgres: RLS is enabled but has no FORCE/policies"]
async fn holdout_rls_forced_policy_filters_cross_tenant_rows() -> anyhow::Result<()> {
    let (state, config) = db_state().await?;
    let a = seed_tenant(&state, &config, "rls-a", &[Permission::TaskRead]).await?;
    let b = seed_tenant(&state, &config, "rls-b", &[Permission::TaskRead]).await?;
    let pool = (*state.db_pool).clone();

    let workspace_a = PgWorkspaceRepository::new(pool.clone())
        .create(Workspace::new(a.org.id, "Holdout RLS A", None))
        .await?;
    let workspace_b = PgWorkspaceRepository::new(pool.clone())
        .create(Workspace::new(b.org.id, "Holdout RLS B", None))
        .await?;
    let task_a = PgTaskRepository::new(pool.clone())
        .create(Task::new(
            workspace_a.id,
            a.org.id,
            a.user.id,
            "holdout-rls-a",
        ))
        .await?;
    let task_b = PgTaskRepository::new(pool.clone())
        .create(Task::new(
            workspace_b.id,
            b.org.id,
            b.user.id,
            "holdout-rls-b",
        ))
        .await?;

    // Catalog contract: RLS enabled, forced, and at least one policy.
    let (enabled, forced): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE oid = 'tasks'::regclass",
    )
    .fetch_one(&pool)
    .await?;
    anyhow::ensure!(enabled, "tasks must have RLS enabled");
    anyhow::ensure!(
        forced,
        "tasks must use FORCE ROW LEVEL SECURITY so the table owner is not exempt"
    );
    let policies: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_policies WHERE schemaname = 'public' AND tablename = 'tasks'",
    )
    .fetch_one(&pool)
    .await?;
    anyhow::ensure!(
        policies > 0,
        "tasks needs an organization_id isolation policy, found none"
    );

    // Application role contract: non-owner, NOBYPASSRLS, least privilege.
    let role_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_holdout_app')",
    )
    .fetch_one(&pool)
    .await?;
    if !role_exists {
        let _ = sqlx::query("CREATE ROLE flora_holdout_app NOLOGIN NOBYPASSRLS")
            .execute(&pool)
            .await?;
    }
    let _ = sqlx::query("GRANT USAGE ON SCHEMA public TO flora_holdout_app")
        .execute(&pool)
        .await?;
    let _ = sqlx::query("GRANT SELECT ON tasks TO flora_holdout_app")
        .execute(&pool)
        .await?;
    let bypasses: bool =
        sqlx::query_scalar("SELECT rolbypassrls FROM pg_roles WHERE rolname = 'flora_holdout_app'")
            .fetch_one(&pool)
            .await?;
    anyhow::ensure!(!bypasses, "application role must not have BYPASSRLS");

    // Behavioral contract: with the GUC set to A, only A's rows are visible.
    let mut tx = pool.begin().await?;
    let _ = sqlx::query("SET LOCAL ROLE flora_holdout_app")
        .execute(&mut *tx)
        .await?;
    let _ = sqlx::query("SELECT set_config('app.current_organization_id', $1, true)")
        .bind(a.org.id.to_string())
        .execute(&mut *tx)
        .await?;
    let visible: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = ANY($1)")
        .bind(vec![task_a.id, task_b.id])
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    anyhow::ensure!(
        visible == vec![task_a.id],
        "RLS with GUC=A must expose only A's task, got {visible:?}"
    );

    // Fail closed: without the GUC no tenant rows are visible.
    let mut tx = pool.begin().await?;
    let _ = sqlx::query("SET LOCAL ROLE flora_holdout_app")
        .execute(&mut *tx)
        .await?;
    let visible: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = ANY($1)")
        .bind(vec![task_a.id, task_b.id])
        .fetch_all(&mut *tx)
        .await?;
    tx.rollback().await?;
    anyhow::ensure!(
        visible.is_empty(),
        "RLS without the tenant GUC must return no rows, got {visible:?}"
    );
    Ok(())
}
