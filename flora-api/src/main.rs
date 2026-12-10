//! Flora API - Entry point.

#![allow(
    clippy::allow_attributes,
    clippy::multiple_crate_versions,
    reason = "Transitive dependency conflicts are unfixable in code."
)]

use flora_api::routes;
use flora_api::state::AppState;
use flora_core::database::create_pool;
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

    // Connect to PostgreSQL and run migrations (single init path)
    let pool = create_pool(&config).await?;
    ensure_runtime_role_bypasses_rls(&pool).await?;
    run_migrations(&pool).await?;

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

/// Fails closed when the runtime pool role would be subject to `FORCE` RLS.
///
/// Superusers and `BYPASSRLS` roles always bypass row security; a table owner
/// without those attributes would see zero rows after the tenant-isolation
/// migration and authentication would fail closed. The app-pool switch to
/// `flora_app` is ADR-0006 step 2 and requires the `SECURITY DEFINER` session
/// lookup first.
async fn ensure_runtime_role_bypasses_rls(pool: &sqlx::PgPool) -> anyhow::Result<()> {
    let bypasses: bool = sqlx::query_scalar(
        "SELECT rolsuper OR rolbypassrls FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(pool)
    .await?;
    anyhow::ensure!(
        bypasses,
        "the runtime pool role must be superuser or BYPASSRLS until ADR-0006 step 2; a NOBYPASSRLS owner would be subject to FORCE RLS and authentication would fail closed"
    );
    Ok(())
}
