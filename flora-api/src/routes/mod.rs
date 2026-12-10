//! Routes module - all API endpoints.

use axum::{Router, routing::get};

pub mod auth;
pub mod bootstrap;
pub mod channels;
pub mod dms;
pub mod files;
pub mod health;
pub mod hitl;
pub mod notes;
pub mod notifications;
pub mod org;
pub mod rbac;
pub mod search;
pub mod tasks;
pub mod websocket;
pub mod workspace;

use crate::AppState;

/// Creates the main application router with all routes registered.
pub fn create_router(app_state: AppState) -> Router {
    // Shared by the metrics endpoint and the rate limiter (degraded-mode
    // counter), so one instance must be created before both layers.
    let metrics = std::sync::Arc::new(crate::middleware::metrics::MetricsState::new(
        std::sync::Arc::clone(&app_state.db_pool),
        app_state.search_service.is_some(),
        app_state.messaging_service.is_some(),
    ));
    Router::new()
        // Health check & discovery (no auth required)
        .route("/health", get(health::health_check))
        .route("/health/ready", get(health::ready_check))
        .route("/health/live", get(health::live_check))
        .route("/metrics", get(health::metrics))
        .route("/llms.txt", get(health::llms_txt))
        // Auth routes (no auth required for login/callback; auth required for logout/refresh)
        .nest("/api/v1/auth", auth::create_auth_router())
        // Local password fallback (POST /auth/password/login) lives in the same router.
        // Public bootstrap: one-time first-seed POST + read-only GET status (no auth required)
        .nest("/api/v1", bootstrap::create_bootstrap_router())
        // Protected API routes (require a verified session Bearer token;
        // organization context comes from the session, not a request header)
        .nest("/api/v1/organizations", org::create_org_router())
        .nest(
            "/api/v1/workspaces",
            workspace::create_workspace_router().with_state(app_state.clone()),
        )
        .nest("/api/v1/channels", channels::create_channels_router())
        .nest("/api/v1/dms", dms::create_dms_router())
        .nest("/api/v1/notes", notes::create_notes_router())
        .nest("/api/v1/tasks", tasks::create_tasks_router())
        .nest("/api/v1/files", files::create_files_router())
        .nest("/api/v1/search", search::create_search_router())
        .nest(
            "/api/v1/roles",
            rbac::create_rbac_router().with_state(app_state.clone()),
        )
        .nest(
            "/api/v1/notifications",
            notifications::create_notifications_router(),
        )
        .nest("/api/v1/hitl", hitl::create_hitl_router())
        // WebSocket for real-time messaging
        .route("/ws", get(websocket::websocket_handler))
        .route("/api/v1/ws", get(websocket::websocket_handler))
        // Rate limiting
        .layer(axum::middleware::from_fn(
            crate::middleware::rate_limit::rate_limit_middleware,
        ))
        .layer(axum::extract::Extension(std::sync::Arc::new(
            crate::middleware::rate_limit::RateLimiterState::with_optional_valkey(
                app_state.valkey.clone(),
                crate::middleware::rate_limit::DEFAULT_GENERAL_LIMIT,
                crate::middleware::rate_limit::DEFAULT_GENERAL_WINDOW_SECS,
            )
            .with_trusted_proxy_hops(app_state.config.app.trusted_proxy_hops)
            .with_metrics(std::sync::Arc::clone(&metrics)),
        )))
        // Wire shared application state to all routes
        .layer(crate::middleware::cors::cors_layer(
            &app_state.config.app.cors_origins,
        ))
        // Metrics wrap rate limiting and CORS so final statuses (incl. 429
        // and CORS preflights) are counted.
        .layer(axum::middleware::from_fn(
            crate::middleware::metrics::metrics_middleware,
        ))
        .layer(axum::extract::Extension(std::sync::Arc::clone(&metrics)))
        // 027: zero-cost per-request spans when no OTel SDK/exporter is configured.
        // `tower-http`'s `trace` feature is already enabled; no new dependency or
        // collector is required. Full OTLP export remains gated (NV).
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(app_state)
}
