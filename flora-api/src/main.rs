//! Flora API - Entry point.

#![allow(
    clippy::allow_attributes,
    clippy::multiple_crate_versions,
    reason = "Transitive dependency conflicts are unfixable in code."
)]

use flora_api::routes;
use flora_api::state::AppState;
use flora_core::database::{create_pool, create_pool_for_url};
use flora_core::migrations::run_migrations;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "flora_api=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = flora_core::config::Config::load()?;
    config.validate()?;

    // Connect to PostgreSQL and run migrations. When a dedicated migration
    // URL is configured (ADR-0006 step 2), migrations run on that privileged
    // pool and it is closed immediately; the app pool itself may then be a
    // non-bypass role such as flora_app.
    let pool = create_pool(&config).await?;
    let bypasses_rls = runtime_role_bypasses_rls(&pool).await?;
    if let Some(migration_url) = config.database.migration_url.as_deref() {
        let migration_pool = create_pool_for_url(&config, migration_url).await?;
        run_migrations(&migration_pool).await?;
        migration_pool.close().await;
    } else if bypasses_rls {
        run_migrations(&pool).await?;
    } else {
        anyhow::bail!(
            "runtime pool role is not superuser/BYPASSRLS and FLORA_DATABASE__MIGRATION_URL is not set: \
             set it to a privileged migration URL (ADR-0006 step 2) or point the pool at a bypass role"
        );
    }
    ensure_runtime_role_ready(&pool, bypasses_rls).await?;

    // Build application state with DB and optional capabilities
    let app_state = AppState::new(pool, config.clone()).await?;

    // Build router and start server
    let listener =
        tokio::net::TcpListener::bind(format!("{}:{}", config.app.host, config.app.port)).await?;

    tracing::info!(
        "Flora API listening on http://{}:{} (search={}, messaging={})",
        config.app.host,
        config.app.port,
        app_state.search_service.is_some(),
        app_state.messaging_service.is_some()
    );

    axum::serve(
        listener,
        routes::create_router(app_state)
            .into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;

    Ok(())
}

/// Reports whether the pool role bypasses row security (superuser or `BYPASSRLS`).
async fn runtime_role_bypasses_rls(pool: &sqlx::PgPool) -> anyhow::Result<bool> {
    let bypasses: bool = sqlx::query_scalar(
        "SELECT rolsuper OR rolbypassrls FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(pool)
    .await?;
    Ok(bypasses)
}

/// Fails closed unless the runtime pool role is ready to serve tenant traffic.
///
/// A bypass role keeps the legacy Seed default (warn-and-continue; application
/// filtering is primary). A non-bypass role such as `flora_app` is subject to
/// `FORCE` RLS, so it may only serve once all sixteen `SECURITY DEFINER`
/// pre-tenant functions (7 lookups + 2 session revocations + 2
/// password-change functions + 3 bootstrap functions from spec 221,
/// plus 2 OIDC user-write functions) exist
/// owned by `flora_secdef` — the ADR-0006
/// step-2 prerequisite proven by spec 213. The probe is catalog-only.
async fn ensure_runtime_role_ready(pool: &sqlx::PgPool, bypasses_rls: bool) -> anyhow::Result<()> {
    if bypasses_rls {
        tracing::warn!(
            "runtime pool role bypasses RLS (legacy default); application-level tenant filtering is the primary isolation"
        );
        return Ok(());
    }
    let ready: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_proc p \
         JOIN pg_roles r ON r.oid = p.proowner \
         JOIN pg_namespace n ON n.oid = p.pronamespace \
         WHERE n.nspname = 'public' AND r.rolname = 'flora_secdef' \
           AND p.proname IN (\
             'flora_lookup_session_by_jti', \
             'flora_lookup_user_by_oidc_subject', \
             'flora_lookup_user_by_email', \
             'flora_lookup_user_for_password_auth', \
             'flora_lookup_membership', \
             'flora_lookup_memberships_by_user', \
             'flora_lookup_org_by_idp', \
             'flora_revoke_session_by_id', \
             'flora_revoke_sessions_for_user_except', \
             'flora_lookup_user_by_id_for_password_auth', \
             'flora_replace_password_hash', \
             'flora_count_non_system_organizations', \
             'flora_replace_password_hash_unconditional', \
             'flora_bootstrap_first_tenant', \
             'flora_bind_oidc_subject', \
             'flora_insert_user'\
           )",
    )
    .fetch_one(pool)
    .await?;
    anyhow::ensure!(
        ready == 16,
        "runtime pool role is not BYPASSRLS but only {ready}/16 SECURITY DEFINER lookup functions are owned by flora_secdef; apply migrations and scripts/db/bootstrap_tenant_roles.sql before pointing the pool at flora_app (ADR-0006 step 2)"
    );
    Ok(())
}
