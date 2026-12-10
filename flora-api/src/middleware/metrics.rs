//! Aggregated HTTP metrics for the public `/metrics` endpoint (cycle 163).
//!
//! std-only in-memory counters updated by [`metrics_middleware`]: requests
//! by method × status class (bounded labels only — never route, workspace,
//! organization, or IP), an aggregate duration histogram, in-flight gauge,
//! and scrape-time gauges rendered by [`render`]. Counters reset on process
//! restart; [`render`] also emits uptime so resets stay visible. Paths
//! `/metrics` itself and `/health*` probes are excluded from counting.
//! Per-route series, a Prometheus client crate, and OTLP remain deferred
//! (research 029/035; ADR-0001 amendment in cycle 163).
//!
//! The `other` classes deliberately absorb what bounded labels cannot
//! distinguish: WebSocket 101 upgrades and HEAD/OPTIONS methods land there.
//! `/llms.txt` is counted (accepted noise at Seed scale); `/metrics` and
//! `/health*` are the only exclusions.

use axum::{
    body::Body,
    extract::Extension,
    http::{Method, Request, Response},
    middleware::Next,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicI64, AtomicU64, Ordering},
    },
    time::Instant,
};

use flora_core::PgPool;

/// Duration histogram bucket thresholds in nanoseconds:
/// 0.05s, 0.1s, 0.3s, 1s, 2.5s (the `+Inf` bucket is the total count).
const BUCKET_THRESHOLDS_NANOS: [u64; 5] = [
    50_000_000,
    100_000_000,
    300_000_000,
    1_000_000_000,
    2_500_000_000,
];
/// Prometheus `le` labels matching [`BUCKET_THRESHOLDS_NANOS`].
const BUCKET_LABELS: [&str; 5] = ["0.05", "0.1", "0.3", "1", "2.5"];
/// Bounded method classes in counter-index order.
const METHOD_NAMES: [&str; 6] = ["get", "post", "put", "patch", "delete", "other"];
/// Bounded status classes in counter-index order.
const STATUS_CLASS_NAMES: [&str; 5] = ["2xx", "3xx", "4xx", "5xx", "other"];

/// In-memory HTTP metrics state, shared via router `Extension` layers.
///
/// The pool handle is only read synchronously at scrape time
/// (`size()`/`num_idle()`); the capability flags are captured once at
/// startup because they do not change during the process lifetime.
#[derive(Debug)]
pub struct MetricsState {
    requests: [AtomicU64; 30],
    buckets: [AtomicU64; 5],
    duration_count: AtomicU64,
    duration_nanos: AtomicU64,
    in_flight: AtomicI64,
    started_at: Instant,
    pool: Arc<PgPool>,
    search_enabled: bool,
    messaging_enabled: bool,
    ratelimit_valkey_fallbacks: AtomicU64,
}

impl MetricsState {
    /// Creates an empty metrics state over the given pool.
    #[must_use]
    pub fn new(pool: Arc<PgPool>, search_enabled: bool, messaging_enabled: bool) -> Self {
        Self {
            requests: std::array::from_fn(|_| AtomicU64::new(0)),
            buckets: std::array::from_fn(|_| AtomicU64::new(0)),
            duration_count: AtomicU64::new(0),
            duration_nanos: AtomicU64::new(0),
            in_flight: AtomicI64::new(0),
            started_at: Instant::now(),
            pool,
            search_enabled,
            messaging_enabled,
            ratelimit_valkey_fallbacks: AtomicU64::new(0),
        }
    }

    /// Records one rate-limiter fallback to the in-memory window after a
    /// Valkey error or timeout. Called once per failure event (the 5 s
    /// cooldown absorbs the rest), never per request.
    pub fn observe_ratelimit_valkey_fallback(&self) {
        let _previous = self
            .ratelimit_valkey_fallbacks
            .fetch_add(1, Ordering::Relaxed);
    }

    /// Number of recorded rate-limiter Valkey fallback events.
    #[must_use]
    pub fn ratelimit_valkey_fallbacks(&self) -> u64 {
        self.ratelimit_valkey_fallbacks.load(Ordering::Relaxed)
    }

    fn observe_duration(&self, nanos: u64) {
        // Count first: any scrape after this point sees bucket <= count.
        let _previous = self.duration_count.fetch_add(1, Ordering::Relaxed);
        let _previous = self.duration_nanos.fetch_add(nanos, Ordering::Relaxed);
        for (index, threshold) in BUCKET_THRESHOLDS_NANOS.iter().enumerate() {
            if nanos <= *threshold {
                let _previous = self.buckets[index].fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

/// Decrements the in-flight gauge on drop, including panic unwinding.
struct InFlightGuard<'a> {
    state: &'a MetricsState,
}

impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        let _previous = self.state.in_flight.fetch_sub(1, Ordering::Relaxed);
    }
}

const fn method_class(method: &Method) -> usize {
    match *method {
        Method::GET => 0,
        Method::POST => 1,
        Method::PUT => 2,
        Method::PATCH => 3,
        Method::DELETE => 4,
        _ => 5,
    }
}

const fn status_class(status: u16) -> usize {
    match status {
        200..=299 => 0,
        300..=399 => 1,
        400..=499 => 2,
        500..=599 => 3,
        _ => 4,
    }
}

/// Counts every request except `/metrics` itself and `/health*` probes.
///
/// Register this middleware outside the rate limiter so rejected requests
/// (429) are counted with their final status.
pub async fn metrics_middleware(
    Extension(state): Extension<Arc<MetricsState>>,
    req: Request<Body>,
    next: Next,
) -> Response<Body> {
    let path = req.uri().path();
    if path == "/metrics" || path.starts_with("/health") {
        return next.run(req).await;
    }
    let method = method_class(req.method());
    let _previous = state.in_flight.fetch_add(1, Ordering::Relaxed);
    let _guard = InFlightGuard { state: &state };
    let started = Instant::now();
    let response = next.run(req).await;
    let nanos = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
    state.observe_duration(nanos);
    let index = method * STATUS_CLASS_NAMES.len() + status_class(response.status().as_u16());
    let _previous = state.requests[index].fetch_add(1, Ordering::Relaxed);
    response
}

/// Renders the Prometheus text exposition for the current state.
///
/// All bounded series are emitted zero-initialised; the two legacy lines
/// (`flora_api_up`, `flora_api_info`) keep their verbatim form, and the
/// rate-limit fallback counter is emitted after them.
#[must_use]
pub fn render(state: &MetricsState) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# HELP flora_http_requests_total HTTP requests by method and status class."
    );
    let _ = writeln!(out, "# TYPE flora_http_requests_total counter");
    for (method_index, method) in METHOD_NAMES.iter().enumerate() {
        for (class_index, class) in STATUS_CLASS_NAMES.iter().enumerate() {
            let index = method_index * STATUS_CLASS_NAMES.len() + class_index;
            let _ = writeln!(
                out,
                "flora_http_requests_total{{method=\"{method}\",status_class=\"{class}\"}} {}",
                state.requests[index].load(Ordering::Relaxed)
            );
        }
    }
    render_duration(&mut out, state);
    render_gauges(&mut out, state);
    out.push_str(
        "# HELP flora_api_up Service process up indicator.\n\
         # TYPE flora_api_up gauge\n\
         flora_api_up 1\n\
         # HELP flora_api_info Static service metadata.\n\
         # TYPE flora_api_info gauge\n\
         flora_api_info{service=\"flora-api\"} 1\n",
    );
    let _ = writeln!(
        out,
        "# HELP flora_ratelimit_valkey_fallbacks_total Times the rate limiter fell back to the in-memory window after a Valkey error or timeout (once per failure event, not per request)."
    );
    let _ = writeln!(out, "# TYPE flora_ratelimit_valkey_fallbacks_total counter");
    let _ = writeln!(
        out,
        "flora_ratelimit_valkey_fallbacks_total {}",
        state.ratelimit_valkey_fallbacks()
    );
    out
}

fn render_duration(out: &mut String, state: &MetricsState) {
    use std::fmt::Write as _;
    let _ = writeln!(
        out,
        "# HELP flora_http_request_duration_seconds HTTP request duration in seconds."
    );
    let _ = writeln!(out, "# TYPE flora_http_request_duration_seconds histogram");
    for (index, label) in BUCKET_LABELS.iter().enumerate() {
        let _ = writeln!(
            out,
            "flora_http_request_duration_seconds_bucket{{le=\"{label}\"}} {}",
            state.buckets[index].load(Ordering::Relaxed)
        );
    }
    // Loaded after the finite buckets so bucket <= count at any instant.
    let duration_count = state.duration_count.load(Ordering::Relaxed);
    let _ = writeln!(
        out,
        "flora_http_request_duration_seconds_bucket{{le=\"+Inf\"}} {duration_count}"
    );
    let nanos = state.duration_nanos.load(Ordering::Relaxed);
    let _ = writeln!(
        out,
        "flora_http_request_duration_seconds_sum {}.{:09}",
        nanos / 1_000_000_000,
        nanos % 1_000_000_000
    );
    let _ = writeln!(
        out,
        "flora_http_request_duration_seconds_count {duration_count}"
    );
}

fn render_gauges(out: &mut String, state: &MetricsState) {
    use std::fmt::Write as _;
    let _ = writeln!(
        out,
        "# HELP flora_http_in_flight_requests Requests currently being handled."
    );
    let _ = writeln!(out, "# TYPE flora_http_in_flight_requests gauge");
    let _ = writeln!(
        out,
        "flora_http_in_flight_requests {}",
        state.in_flight.load(Ordering::Relaxed).max(0)
    );
    let pool_size = state.pool.size();
    let pool_idle = u64::try_from(state.pool.num_idle()).unwrap_or(u64::MAX);
    let _ = writeln!(
        out,
        "# HELP flora_db_pool_connections Database pool connections owned by this process."
    );
    let _ = writeln!(out, "# TYPE flora_db_pool_connections gauge");
    let _ = writeln!(
        out,
        "flora_db_pool_connections{{state=\"size\"}} {}",
        u64::from(pool_size)
    );
    let _ = writeln!(
        out,
        "flora_db_pool_connections{{state=\"idle\"}} {pool_idle}"
    );
    let _ = writeln!(
        out,
        "flora_db_pool_connections{{state=\"active\"}} {}",
        u64::from(pool_size).saturating_sub(pool_idle)
    );
    let _ = writeln!(
        out,
        "# HELP flora_process_uptime_seconds Seconds since this process started (counters reset on restart)."
    );
    let _ = writeln!(out, "# TYPE flora_process_uptime_seconds gauge");
    let _ = writeln!(
        out,
        "flora_process_uptime_seconds {}",
        state.started_at.elapsed().as_secs()
    );
    let _ = writeln!(
        out,
        "# HELP flora_capability_enabled Optional capabilities enabled in this process (1 enabled, 0 disabled)."
    );
    let _ = writeln!(out, "# TYPE flora_capability_enabled gauge");
    let _ = writeln!(
        out,
        "flora_capability_enabled{{capability=\"search\"}} {}",
        u8::from(state.search_enabled)
    );
    let _ = writeln!(
        out,
        "flora_capability_enabled{{capability=\"messaging\"}} {}",
        u8::from(state.messaging_enabled)
    );
}
#[cfg(test)]
#[expect(
    clippy::expect_used,
    reason = "test-only pool construction: a failure here is a test bug, not a production path"
)]
mod tests {
    use super::*;
    use axum::Router;
    use axum::http::StatusCode;
    use axum::routing::{get, post};
    use tower::ServiceExt;

    fn test_state() -> Arc<MetricsState> {
        let pool = PgPool::connect_lazy("postgresql://localhost/flora_test").expect("test pool");
        Arc::new(MetricsState::new(Arc::new(pool), false, true))
    }

    #[tokio::test]
    async fn render_emits_legacy_lines_and_zero_initialised_series() {
        let state = test_state();
        let body = render(&state);
        assert!(body.contains("flora_api_up 1"));
        assert!(body.contains("flora_api_info{service=\"flora-api\"} 1"));
        assert_eq!(body.matches("# HELP flora_http_requests_total").count(), 1);
        assert!(body.contains("flora_http_requests_total{method=\"get\",status_class=\"2xx\"} 0"));
        assert!(
            body.contains("flora_http_requests_total{method=\"other\",status_class=\"other\"} 0")
        );
        assert!(body.contains("flora_http_request_duration_seconds_bucket{le=\"+Inf\"} 0"));
        assert!(body.contains("flora_http_request_duration_seconds_count 0"));
        assert!(body.contains("flora_capability_enabled{capability=\"messaging\"} 1"));
        assert!(body.contains("flora_capability_enabled{capability=\"search\"} 0"));
        assert!(body.contains(
            "# HELP flora_ratelimit_valkey_fallbacks_total Times the rate limiter fell back"
        ));
        assert!(body.contains("flora_ratelimit_valkey_fallbacks_total 0"));
        assert!(body.ends_with('\n'));
        // Line-exact exposition checks (ACR cycle 163 C-1): a TYPE line
        // glued to the first sample would still satisfy contains() above.
        let lines: Vec<&str> = body.lines().collect();
        for expected in [
            "# TYPE flora_http_requests_total counter",
            "# TYPE flora_http_request_duration_seconds histogram",
            "# TYPE flora_http_in_flight_requests gauge",
            "# TYPE flora_db_pool_connections gauge",
            "# TYPE flora_process_uptime_seconds gauge",
            "# TYPE flora_capability_enabled gauge",
            "# TYPE flora_ratelimit_valkey_fallbacks_total counter",
        ] {
            assert!(lines.contains(&expected), "missing exact line: {expected}");
        }
        assert!(!body.contains("counterflora"));
        assert!(!body.contains("gaugeflora"));
        assert!(!body.contains("histogramflora"));
        assert!(body.contains("flora_db_pool_connections{state=\"size\"} 0"));
        assert!(body.contains("flora_db_pool_connections{state=\"idle\"} 0"));
        assert!(body.contains("flora_db_pool_connections{state=\"active\"} 0"));
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("flora_process_uptime_seconds "))
        );
    }

    #[tokio::test]
    async fn ratelimit_fallback_counter_increments_and_renders_exact_value() {
        let state = test_state();
        assert_eq!(state.ratelimit_valkey_fallbacks(), 0);
        state.observe_ratelimit_valkey_fallback();
        let body = render(&state);
        assert_eq!(state.ratelimit_valkey_fallbacks(), 1);
        assert_eq!(
            body.lines()
                .filter(|line| *line == "flora_ratelimit_valkey_fallbacks_total 1")
                .count(),
            1,
            "counter sample must be rendered exactly once with the current value"
        );
    }

    #[test]
    fn classifiers_are_bounded() {
        assert_eq!(status_class(101), 4);
        assert_eq!(status_class(200), 0);
        assert_eq!(status_class(301), 1);
        assert_eq!(status_class(404), 2);
        assert_eq!(status_class(503), 3);
        assert_eq!(status_class(600), 4);
        assert_eq!(method_class(&Method::GET), 0);
        assert_eq!(method_class(&Method::POST), 1);
        assert_eq!(method_class(&Method::PUT), 2);
        assert_eq!(method_class(&Method::PATCH), 3);
        assert_eq!(method_class(&Method::DELETE), 4);
        assert_eq!(method_class(&Method::HEAD), 5);
        assert_eq!(method_class(&Method::OPTIONS), 5);
    }

    #[tokio::test]
    async fn observe_duration_counts_first_and_buckets_cumulatively() {
        let state = test_state();
        state.observe_duration(50_000_000);
        assert_eq!(state.duration_count.load(Ordering::Relaxed), 1);
        assert_eq!(state.buckets[0].load(Ordering::Relaxed), 1);
        state.observe_duration(50_000_001);
        assert_eq!(state.duration_count.load(Ordering::Relaxed), 2);
        assert_eq!(state.buckets[0].load(Ordering::Relaxed), 1);
        assert_eq!(state.buckets[1].load(Ordering::Relaxed), 2);
    }

    #[tokio::test]
    async fn middleware_counts_and_excludes_metrics_and_health()
    -> Result<(), Box<dyn std::error::Error>> {
        let state = test_state();
        let app = Router::new()
            .route("/api/v1/auth/password/login", post(|| async { "ok" }))
            .route("/health", get(|| async { "ok" }))
            .route("/metrics", get(|| async { "metrics" }))
            .layer(axum::middleware::from_fn(metrics_middleware))
            .layer(Extension(Arc::clone(&state)));
        for _ in 0..2 {
            let req = Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/password/login")
                .body(Body::empty())?;
            assert_eq!(app.clone().oneshot(req).await?.status(), StatusCode::OK);
        }
        let req = Request::builder()
            .method(Method::GET)
            .uri("/does-not-exist")
            .body(Body::empty())?;
        assert_eq!(
            app.clone().oneshot(req).await?.status(),
            StatusCode::NOT_FOUND
        );
        for uri in ["/health", "/metrics"] {
            let req = Request::builder()
                .method(Method::GET)
                .uri(uri)
                .body(Body::empty())?;
            assert_eq!(app.clone().oneshot(req).await?.status(), StatusCode::OK);
        }
        assert_eq!(
            state.requests[5].load(Ordering::Relaxed),
            2,
            "POST 2xx counted twice"
        );
        assert_eq!(
            state.requests[2].load(Ordering::Relaxed),
            1,
            "GET 4xx counted once"
        );
        let total: u64 = state
            .requests
            .iter()
            .map(|counter| counter.load(Ordering::Relaxed))
            .sum();
        assert_eq!(total, 3, "health/metrics excluded, total counted = 3");
        assert_eq!(state.in_flight.load(Ordering::Relaxed), 0);
        let rendered = render(&state);
        assert!(rendered.contains("flora_http_request_duration_seconds_count 3"));
        Ok(())
    }

    #[expect(
        clippy::panic,
        reason = "test-only handler panic: proves the in-flight guard unwinds to zero"
    )]
    async fn boom_handler() -> &'static str {
        panic!("boom")
    }

    #[tokio::test]
    async fn in_flight_returns_to_zero_when_handler_panics() {
        let state = test_state();
        let app = Router::new()
            .route("/boom", get(boom_handler))
            .layer(axum::middleware::from_fn(metrics_middleware))
            .layer(Extension(Arc::clone(&state)));
        let req = Request::builder()
            .method(Method::GET)
            .uri("/boom")
            .body(Body::empty())
            .expect("request");
        let joined = tokio::spawn(async move { app.oneshot(req).await }).await;
        assert!(
            joined.is_err(),
            "handler panic must surface as a join error"
        );
        assert_eq!(state.in_flight.load(Ordering::Relaxed), 0);
    }

    #[tokio::test]
    async fn cors_preflight_is_counted_outside_cors() -> Result<(), Box<dyn std::error::Error>> {
        let state = test_state();
        let app = Router::new()
            .route("/x", get(|| async { "ok" }))
            .layer(crate::middleware::cors::cors_layer(&[
                "http://127.0.0.1:4173".to_owned(),
            ]))
            .layer(axum::middleware::from_fn(metrics_middleware))
            .layer(Extension(Arc::clone(&state)));
        let req = Request::builder()
            .method(Method::OPTIONS)
            .uri("/x")
            .header("origin", "http://127.0.0.1:4173")
            .header("access-control-request-method", "GET")
            .body(Body::empty())?;
        let response = app.oneshot(req).await?;
        assert_eq!(response.status(), StatusCode::OK);
        let index = method_class(&Method::OPTIONS) * STATUS_CLASS_NAMES.len() + status_class(200);
        assert_eq!(state.requests[index].load(Ordering::Relaxed), 1);
        Ok(())
    }
}
