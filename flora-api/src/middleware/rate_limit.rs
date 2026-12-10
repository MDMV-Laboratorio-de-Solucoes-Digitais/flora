//! Rate limiting middleware using Valkey with in-memory fallback.
//!
//! Per T014 & FR-020:
//! - 5 login attempts/minute per IP
//! - 5 bootstrap attempts/minute per IP
//! - 20 token refreshes/minute per IP
//! - 10 invite acceptances/hour per IP
//! - 100 requests/minute default for general endpoints

use axum::{
    body::Body,
    extract::{ConnectInfo, Extension},
    http::{HeaderMap, Request, Response, StatusCode},
    middleware::Next,
};
use redis::aio::ConnectionManager;
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::RwLock;
use tracing::warn;

use crate::middleware::metrics::MetricsState;

/// Default general-purpose budget (requests per window).
pub const DEFAULT_GENERAL_LIMIT: usize = 100;
/// Default general-purpose window, in seconds.
pub const DEFAULT_GENERAL_WINDOW_SECS: u64 = 60;

/// Prune trigger for the in-memory fallback.
///
/// Every unique client IP creates one bucket per endpoint class and expired
/// buckets are pruned only on the next hit, so without a threshold a
/// long-running process would accumulate every IP it ever saw. Crossing the
/// threshold prunes all empty buckets; live buckets are never evicted.
const IN_MEMORY_PRUNE_THRESHOLD: usize = 4_096;

/// Maximum time a request may wait on Valkey before using the in-memory
/// fallback. Bounds the latency cost when Valkey is slow or unreachable.
const VALKEY_CHECK_TIMEOUT: Duration = Duration::from_millis(100);

/// After a Valkey failure, skip Valkey for this long instead of paying the
/// timeout on every request while it is down.
const VALKEY_COOLDOWN: Duration = Duration::from_secs(5);

/// Atomic increment-and-expire. `INCR` followed by a separate `EXPIRE`
/// leaves a counter without TTL when the second command fails, which would
/// block that key until an operator deletes it. `EVAL` makes both atomic and
/// repairs a legacy key that lost its TTL.
const VALKEY_INCR_EXPIRE_SCRIPT: &str = r"
local current = redis.call('INCR', KEYS[1])
if current == 1 then
  redis.call('EXPIRE', KEYS[1], ARGV[1])
else
  local ttl = redis.call('TTL', KEYS[1])
  if ttl < 0 then
    redis.call('EXPIRE', KEYS[1], ARGV[1])
  end
end
return current
";

/// One key's sliding window in the in-memory fallback.
#[derive(Debug)]
struct InMemoryBucket {
    window: Duration,
    hits: Vec<Instant>,
}

/// State for the rate limiter supporting Valkey (Redis) backend with in-memory fallback.
#[derive(Clone)]
pub struct RateLimiterState {
    redis: Option<ConnectionManager>,
    in_memory: Arc<RwLock<HashMap<String, InMemoryBucket>>>,
    /// Epoch millis until which the Valkey path is skipped; `0` means healthy.
    valkey_cooldown_until: Arc<AtomicU64>,
    /// Optional metrics state; when present, Valkey failure events increment
    /// the degraded-mode counter exposed by `/metrics`.
    metrics: Option<Arc<MetricsState>>,
    default_limit: usize,
    default_window: Duration,
    trusted_proxy_hops: u8,
}

impl std::fmt::Debug for RateLimiterState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RateLimiterState")
            .field("default_limit", &self.default_limit)
            .field("default_window", &self.default_window)
            .field("trusted_proxy_hops", &self.trusted_proxy_hops)
            .field("has_valkey", &self.redis.is_some())
            .field("valkey_degraded", &self.valkey_degraded())
            .finish_non_exhaustive()
    }
}

impl RateLimiterState {
    /// Creates a new in-memory `RateLimiterState`.
    #[must_use]
    pub fn new(limit: usize, window_secs: u64) -> Self {
        Self {
            redis: None,
            in_memory: Arc::new(RwLock::new(HashMap::new())),
            valkey_cooldown_until: Arc::new(AtomicU64::new(0)),
            metrics: None,
            default_limit: limit,
            default_window: Duration::from_secs(window_secs),
            trusted_proxy_hops: 0,
        }
    }

    /// Creates a new `RateLimiterState` with an optional Valkey connection manager.
    #[must_use]
    pub fn with_optional_valkey(
        valkey: Option<ConnectionManager>,
        limit: usize,
        window_secs: u64,
    ) -> Self {
        Self {
            redis: valkey,
            in_memory: Arc::new(RwLock::new(HashMap::new())),
            valkey_cooldown_until: Arc::new(AtomicU64::new(0)),
            metrics: None,
            default_limit: limit,
            default_window: Duration::from_secs(window_secs),
            trusted_proxy_hops: 0,
        }
    }

    /// Attaches the shared metrics state so degraded-mode Valkey failures are
    /// observable at `/metrics`.
    #[must_use]
    pub fn with_metrics(mut self, metrics: Arc<MetricsState>) -> Self {
        self.metrics = Some(metrics);
        self
    }

    /// Records one Valkey failure event: arms the cooldown (so the next
    /// requests skip Valkey instead of paying the timeout) and increments the
    /// degraded-mode counter when metrics are attached.
    fn record_valkey_failure(&self, now_millis: u64) {
        if let Some(metrics) = &self.metrics {
            metrics.observe_ratelimit_valkey_fallback();
        }
        let cooldown_millis = u64::try_from(VALKEY_COOLDOWN.as_millis()).unwrap_or(u64::MAX);
        self.valkey_cooldown_until.store(
            now_millis.saturating_add(cooldown_millis),
            Ordering::Relaxed,
        );
    }

    fn valkey_degraded(&self) -> bool {
        epoch_millis() < self.valkey_cooldown_until.load(Ordering::Relaxed)
    }

    /// Sets how many of the closest proxy hops are trusted for client-IP
    /// resolution (see [`client_ip_from_headers`]).
    #[must_use]
    pub const fn with_trusted_proxy_hops(mut self, trusted_proxy_hops: u8) -> Self {
        self.trusted_proxy_hops = trusted_proxy_hops;
        self
    }

    /// Checks if a request for the given key is allowed under the rate limit.
    /// Returns `true` if allowed, `false` if exceeded.
    pub async fn check_rate_limit(&self, key: &str, limit: usize, window_secs: u64) -> bool {
        // Try Valkey first if configured. EVAL keeps INCR and EXPIRE atomic so
        // a partial failure can never mint a counter without TTL. The timeout
        // and cooldown keep an outage from adding latency to every request.
        if let Some(ref conn) = self.redis {
            let now_millis = epoch_millis();
            if now_millis >= self.valkey_cooldown_until.load(Ordering::Relaxed) {
                let mut conn = conn.clone();
                let redis_key = format!("ratelimit:{key}");
                let mut command = redis::cmd("EVAL");
                let _ = command
                    .arg(VALKEY_INCR_EXPIRE_SCRIPT)
                    .arg(1)
                    .arg(&redis_key)
                    .arg(window_secs);
                let query = command.query_async::<i64>(&mut conn);

                match tokio::time::timeout(VALKEY_CHECK_TIMEOUT, query).await {
                    Ok(Ok(count)) => {
                        self.valkey_cooldown_until.store(0, Ordering::Relaxed);
                        return count <= i64::try_from(limit).unwrap_or(i64::MAX);
                    }
                    Ok(Err(error)) => warn!(
                        %error,
                        "Valkey rate limit check failed, falling back to in-memory store"
                    ),
                    Err(_) => {
                        warn!("Valkey rate limit check timed out, falling back to in-memory store");
                    }
                }

                self.record_valkey_failure(now_millis);
            }
        }

        // In-memory sliding window check
        let now = Instant::now();
        let window = Duration::from_secs(window_secs);
        let mut map = self.in_memory.write().await;

        if map.len() > IN_MEMORY_PRUNE_THRESHOLD {
            map.retain(|_, bucket| {
                let bucket_window = bucket.window;
                bucket
                    .hits
                    .retain(|&ts| now.duration_since(ts) <= bucket_window);
                !bucket.hits.is_empty()
            });
        }

        let bucket = map.entry(key.to_owned()).or_insert_with(|| InMemoryBucket {
            window,
            hits: Vec::new(),
        });
        let bucket_window = bucket.window;

        bucket
            .hits
            .retain(|&ts| now.duration_since(ts) <= bucket_window);

        let exceeded = bucket.hits.len() >= limit;
        if !exceeded {
            bucket.hits.push(now);
        }
        drop(map);
        !exceeded
    }

    /// Cleans up expired in-memory entries, honouring each bucket's window.
    pub async fn cleanup(&self) {
        let now = Instant::now();
        let mut map = self.in_memory.write().await;

        map.retain(|_, bucket| {
            let bucket_window = bucket.window;
            bucket
                .hits
                .retain(|&ts| now.duration_since(ts) <= bucket_window);
            !bucket.hits.is_empty()
        });
    }
}

impl Default for RateLimiterState {
    fn default() -> Self {
        Self::new(DEFAULT_GENERAL_LIMIT, DEFAULT_GENERAL_WINDOW_SECS)
    }
}

/// Milliseconds since the Unix epoch, saturating at the numeric bounds.
fn epoch_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}

/// Endpoint class used by the rate-limit middleware.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RateLimitClass {
    Login,
    PasswordLogin,
    Refresh,
    Invite,
    Bootstrap,
    General,
}

/// Classify a request path into a rate-limit bucket.
///
/// Matching by suffix covers the mounted `/api/v1/...` routes and legacy paths
/// without the prefix. See `routes::mod::create_router` for the mounted prefixes.
fn classify_endpoint(path: &str) -> RateLimitClass {
    if path.ends_with("/bootstrap") {
        RateLimitClass::Bootstrap
    } else if path.ends_with("/auth/password/login") {
        RateLimitClass::PasswordLogin
    } else if path.ends_with("/auth/login") {
        RateLimitClass::Login
    } else if path.ends_with("/auth/refresh") {
        RateLimitClass::Refresh
    } else if path.ends_with("/users/invite")
        || path.ends_with("/invites")
        || path.ends_with("/invitations")
    {
        RateLimitClass::Invite
    } else {
        RateLimitClass::General
    }
}

/// Derives the client IP from forwarding headers when they are trusted.
///
/// With `trusted_proxy_hops == 0` headers are never trusted (returns
/// `None`). With `h` trusted hops (counting the immediate peer proxy) the
/// client is the entry at `entries[len - h]`: each trusted proxy appends
/// one entry, so entries left of it are client claims and must be ignored.
/// `x-real-ip` is only honoured when hops are trusted and no
/// `x-forwarded-for` header is present. Only the last `hops` raw segments
/// form the trust window and every segment in it must parse, otherwise
/// resolution fails closed to the peer.
#[must_use]
pub(crate) fn client_ip_from_headers(
    headers: &HeaderMap,
    trusted_proxy_hops: u8,
) -> Option<IpAddr> {
    if trusted_proxy_hops == 0 {
        return None;
    }
    // Only the last `hops` raw segments form the trust window: every
    // trusted proxy appends exactly one entry, so the client is the first
    // entry of that window and everything left of it is a client claim.
    // If any window segment does not parse, fail closed (return `None`)
    // instead of shifting the window onto a claimed entry. Garbage left
    // of the window is tolerated. `x-real-ip` is consulted only when no
    // `x-forwarded-for` header is present at all.
    let mut segments: Vec<&str> = Vec::new();
    let mut saw_forwarded_for = false;
    for value in headers.get_all("x-forwarded-for") {
        saw_forwarded_for = true;
        if let Ok(value) = value.to_str() {
            segments.extend(value.split(',').map(str::trim));
        }
    }
    if saw_forwarded_for {
        let hops = usize::from(trusted_proxy_hops);
        if segments.len() < hops {
            return None;
        }
        let window = &segments[segments.len() - hops..];
        for segment in window {
            if segment.parse::<IpAddr>().is_err() {
                return None;
            }
        }
        return window
            .first()
            .and_then(|segment| segment.parse::<IpAddr>().ok());
    }
    headers
        .get("x-real-ip")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<IpAddr>().ok())
}

/// Resolves the client IP for rate limiting: trusted forwarding headers
/// first, then the TCP peer, then loopback (pre-existing fallback).
#[must_use]
pub(crate) fn resolve_client_ip(
    headers: &HeaderMap,
    trusted_proxy_hops: u8,
    peer: Option<IpAddr>,
) -> IpAddr {
    client_ip_from_headers(headers, trusted_proxy_hops)
        .or(peer)
        .map_or_else(|| IpAddr::from([127, 0, 0, 1]), canonical_ip)
}

/// Normalizes IPv4-mapped IPv6 addresses (`::ffff:a.b.c.d`) to IPv4 so the
/// peer and forwarded forms of the same client share one bucket.
pub(crate) fn canonical_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(addr) => addr.to_ipv4_mapped().map_or(IpAddr::V6(addr), IpAddr::V4),
        other @ IpAddr::V4(_) => other,
    }
}

/// Rate limiting middleware evaluating endpoint-specific limits per FR-020.
///
/// # Errors
///
/// Returns 429 Too Many Requests if rate limit is exceeded.
pub async fn rate_limit_middleware(
    Extension(state): Extension<Arc<RateLimiterState>>,
    req: Request<Body>,
    next: Next,
) -> Result<Response<Body>, StatusCode> {
    // `ConnectInfo` arrives as a request extension from
    // `into_make_service_with_connect_info`; reading it directly avoids the
    // required-extractor panic when a router has no peer wired.
    let peer_ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip());
    let ip = resolve_client_ip(req.headers(), state.trusted_proxy_hops, peer_ip);

    let path = req.uri().path();

    // Determine limit and window based on endpoint (FR-020)
    let (key, limit, window_secs) = match classify_endpoint(path) {
        RateLimitClass::PasswordLogin => (format!("password_login:{ip}"), 5, 60),
        RateLimitClass::Login => (format!("login:{ip}"), 5, 60),
        RateLimitClass::Bootstrap => (format!("bootstrap:{ip}"), 5, 60),
        // Keyed by resolved IP only: an unauthenticated `x-user-id` header
        // must not let a client mint a fresh bucket per request.
        RateLimitClass::Refresh => (format!("refresh:{ip}"), 20, 60),
        RateLimitClass::Invite => (format!("invite:{ip}"), 10, 3600),
        RateLimitClass::General => (
            format!("gen:{ip}"),
            state.default_limit,
            state.default_window.as_secs(),
        ),
    };

    let allowed = state.check_rate_limit(&key, limit, window_secs).await;

    if !allowed {
        warn!(ip = %ip, path = %path, key = %key, "Rate limit exceeded");
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    Ok(next.run(req).await)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::Router;
    use axum::http::{HeaderName, HeaderValue};
    use axum::routing::post;
    use std::net::Ipv4Addr;
    use tower::ServiceExt;

    #[test]
    fn classifies_login_paths() {
        assert_eq!(
            classify_endpoint("/api/v1/auth/login"),
            RateLimitClass::Login
        );
        assert_eq!(classify_endpoint("/auth/login"), RateLimitClass::Login);
    }

    #[test]
    fn classifies_password_login_paths_before_oidc_login() {
        assert_eq!(
            classify_endpoint("/api/v1/auth/password/login"),
            RateLimitClass::PasswordLogin
        );
        assert_eq!(
            classify_endpoint("/auth/password/login"),
            RateLimitClass::PasswordLogin
        );
        assert_eq!(
            classify_endpoint("/api/v1/auth/login"),
            RateLimitClass::Login
        );
    }

    #[test]
    fn classifies_refresh_paths() {
        assert_eq!(
            classify_endpoint("/api/v1/auth/refresh"),
            RateLimitClass::Refresh
        );
        assert_eq!(classify_endpoint("/auth/refresh"), RateLimitClass::Refresh);
    }

    #[test]
    fn classifies_invite_paths() {
        assert_eq!(
            classify_endpoint("/api/v1/users/invite"),
            RateLimitClass::Invite
        );
        assert_eq!(classify_endpoint("/invites"), RateLimitClass::Invite);
        assert_eq!(classify_endpoint("/invitations"), RateLimitClass::Invite);
    }

    #[test]
    fn classifies_general_paths() {
        assert_eq!(classify_endpoint("/health"), RateLimitClass::General);
        assert_eq!(classify_endpoint("/api/v1/tasks"), RateLimitClass::General);
    }

    #[tokio::test]
    async fn test_in_memory_rate_limiter_allows_under_limit() {
        let limiter = RateLimiterState::new(3, 60);
        assert!(limiter.check_rate_limit("test-key-1", 3, 60).await);
        assert!(limiter.check_rate_limit("test-key-1", 3, 60).await);
        assert!(limiter.check_rate_limit("test-key-1", 3, 60).await);
        // Exceed limit
        assert!(!limiter.check_rate_limit("test-key-1", 3, 60).await);
    }

    #[tokio::test]
    async fn test_in_memory_rate_limiter_distinct_keys() {
        let limiter = RateLimiterState::new(1, 60);
        assert!(limiter.check_rate_limit("user-1", 1, 60).await);
        assert!(!limiter.check_rate_limit("user-1", 1, 60).await);
        assert!(limiter.check_rate_limit("user-2", 1, 60).await);
    }

    fn peer_ip() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9))
    }

    fn forwarded_headers(xff: &'static str) -> HeaderMap {
        HeaderMap::from_iter([(
            HeaderName::from_static("x-forwarded-for"),
            HeaderValue::from_static(xff),
        )])
    }

    #[test]
    fn resolve_hops_zero_ignores_spoofed_forwarded_for() {
        let headers = forwarded_headers("198.51.100.7, 198.51.100.8");
        assert_eq!(
            resolve_client_ip(&headers, 0, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9))
        );
    }

    #[test]
    fn resolve_hops_one_uses_entry_appended_by_trusted_proxy() {
        let headers = forwarded_headers("198.51.100.7, 203.0.113.5");
        assert_eq!(
            resolve_client_ip(&headers, 1, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 5))
        );
    }

    #[test]
    fn resolve_hops_two_skips_two_rightmost_entries() {
        let headers = forwarded_headers("198.51.100.7, 203.0.113.5, 203.0.113.6");
        assert_eq!(
            resolve_client_ip(&headers, 2, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 5))
        );
    }

    #[test]
    fn resolve_short_chain_falls_back_to_peer() {
        let headers = forwarded_headers("203.0.113.5");
        assert_eq!(
            resolve_client_ip(&headers, 2, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9))
        );
    }

    #[test]
    fn resolve_unparsable_entries_are_filtered() {
        let headers = forwarded_headers("garbage, 203.0.113.5");
        assert_eq!(
            resolve_client_ip(&headers, 1, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 5))
        );
    }

    #[test]
    fn resolve_x_real_ip_only_trusted_with_hops() {
        let headers = HeaderMap::from_iter([(
            HeaderName::from_static("x-real-ip"),
            HeaderValue::from_static("203.0.113.7"),
        )]);
        assert_eq!(
            resolve_client_ip(&headers, 0, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9))
        );
        assert_eq!(
            resolve_client_ip(&headers, 1, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7))
        );
    }

    #[test]
    fn resolve_ipv6_forwarded_entry() {
        let headers = forwarded_headers("2001:db8::1");
        assert_eq!(
            resolve_client_ip(&headers, 1, Some(peer_ip())),
            IpAddr::V6(std::net::Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1))
        );
    }

    #[test]
    fn resolve_without_peer_or_trust_falls_back_to_loopback() {
        let headers = forwarded_headers("198.51.100.7");
        assert_eq!(
            resolve_client_ip(&headers, 0, None),
            IpAddr::from([127, 0, 0, 1])
        );
    }

    #[test]
    fn resolve_short_chain_with_x_real_ip_falls_back_to_peer() {
        let headers = HeaderMap::from_iter([
            (
                HeaderName::from_static("x-forwarded-for"),
                HeaderValue::from_static("203.0.113.5"),
            ),
            (
                HeaderName::from_static("x-real-ip"),
                HeaderValue::from_static("198.51.100.99"),
            ),
        ]);
        assert_eq!(
            resolve_client_ip(&headers, 2, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9))
        );
    }

    #[test]
    fn resolve_garbage_inside_trusted_window_fails_closed() {
        let headers = forwarded_headers("198.51.100.7, unknown, 203.0.113.6");
        assert_eq!(
            resolve_client_ip(&headers, 2, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9))
        );
    }

    #[test]
    fn resolve_multiple_forwarded_for_headers_are_combined() {
        let headers = HeaderMap::from_iter([
            (
                HeaderName::from_static("x-forwarded-for"),
                HeaderValue::from_static("198.51.100.7"),
            ),
            (
                HeaderName::from_static("x-forwarded-for"),
                HeaderValue::from_static("203.0.113.5"),
            ),
        ]);
        assert_eq!(
            resolve_client_ip(&headers, 1, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 5))
        );
        assert_eq!(
            resolve_client_ip(&headers, 2, Some(peer_ip())),
            IpAddr::V4(Ipv4Addr::new(198, 51, 100, 7))
        );
    }

    fn probe_router(state: Arc<RateLimiterState>, peer: SocketAddr) -> Router {
        Router::new()
            .route("/api/v1/auth/password/login", post(|| async { "ok" }))
            .route("/api/v1/auth/refresh", post(|| async { "ok" }))
            .layer(axum::middleware::from_fn(rate_limit_middleware))
            .layer(Extension(state))
            .layer(Extension(ConnectInfo(peer)))
    }

    async fn probe(
        app: &Router,
        uri: &str,
        headers: &[(&str, String)],
    ) -> Result<StatusCode, Box<dyn std::error::Error>> {
        let mut builder = Request::builder().method(axum::http::Method::POST).uri(uri);
        for (name, value) in headers {
            builder = builder.header(*name, value.clone());
        }
        let response = app.clone().oneshot(builder.body(Body::empty())?).await?;
        Ok(response.status())
    }

    fn probe_peer() -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9)), 54321)
    }

    #[tokio::test]
    async fn spoofed_xff_does_not_reset_login_bucket_with_zero_hops()
    -> Result<(), Box<dyn std::error::Error>> {
        let app = probe_router(Arc::new(RateLimiterState::default()), probe_peer());
        for i in 1..=5u8 {
            let status = probe(
                &app,
                "/api/v1/auth/password/login",
                &[("x-forwarded-for", format!("198.51.100.{i}"))],
            )
            .await?;
            assert_eq!(status, StatusCode::OK);
        }
        let status = probe(
            &app,
            "/api/v1/auth/password/login",
            &[("x-forwarded-for", "198.51.100.200".to_owned())],
        )
        .await?;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        Ok(())
    }

    #[tokio::test]
    async fn hops_one_buckets_by_real_client_behind_proxy() -> Result<(), Box<dyn std::error::Error>>
    {
        let state = RateLimiterState::default().with_trusted_proxy_hops(1);
        let app = probe_router(Arc::new(state), probe_peer());
        for i in 1..=5u8 {
            let status = probe(
                &app,
                "/api/v1/auth/password/login",
                &[("x-forwarded-for", format!("198.51.100.{i}, 203.0.113.5"))],
            )
            .await?;
            assert_eq!(status, StatusCode::OK);
        }
        let status = probe(
            &app,
            "/api/v1/auth/password/login",
            &[("x-forwarded-for", "198.51.100.200, 203.0.113.5".to_owned())],
        )
        .await?;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        // A distinct real client behind the same proxy keeps its own bucket.
        let other = probe(
            &app,
            "/api/v1/auth/password/login",
            &[("x-forwarded-for", "198.51.100.200, 203.0.113.6".to_owned())],
        )
        .await?;
        assert_eq!(other, StatusCode::OK);
        Ok(())
    }

    #[tokio::test]
    async fn forged_x_user_id_does_not_reset_refresh_bucket()
    -> Result<(), Box<dyn std::error::Error>> {
        let app = probe_router(Arc::new(RateLimiterState::default()), probe_peer());
        for i in 1..=20u8 {
            let status = probe(
                &app,
                "/api/v1/auth/refresh",
                &[("x-user-id", format!("user-{i}"))],
            )
            .await?;
            assert_eq!(status, StatusCode::OK);
        }
        let status = probe(
            &app,
            "/api/v1/auth/refresh",
            &[("x-user-id", "user-999".to_owned())],
        )
        .await?;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        Ok(())
    }

    #[tokio::test]
    async fn cleanup_honours_each_bucket_window() {
        let state = RateLimiterState::default();
        let now = Instant::now();
        let expired_at = now.checked_sub(Duration::from_secs(5)).unwrap_or(now);
        {
            let mut map = state.in_memory.write().await;
            let _ = map.insert(
                "short-window".to_owned(),
                InMemoryBucket {
                    window: Duration::from_secs(1),
                    hits: vec![expired_at],
                },
            );
            let _ = map.insert(
                "long-window".to_owned(),
                InMemoryBucket {
                    window: Duration::from_secs(3_600),
                    hits: vec![expired_at],
                },
            );
            drop(map);
        }

        state.cleanup().await;

        let (short_alive, long_alive) = {
            let map = state.in_memory.read().await;
            (
                map.contains_key("short-window"),
                map.contains_key("long-window"),
            )
        };
        assert!(!short_alive);
        assert!(
            long_alive,
            "a bucket inside its hourly window must survive cleanup"
        );
    }

    #[tokio::test]
    async fn bucket_cap_prunes_stale_entries() {
        let state = RateLimiterState::default();
        let now = Instant::now();
        let expired_at = now.checked_sub(Duration::from_secs(60)).unwrap_or(now);
        {
            let mut map = state.in_memory.write().await;
            for i in 0..=IN_MEMORY_PRUNE_THRESHOLD {
                let _ = map.insert(
                    format!("stale-{i}"),
                    InMemoryBucket {
                        window: Duration::from_secs(1),
                        hits: vec![expired_at],
                    },
                );
            }
            drop(map);
        }

        assert!(state.check_rate_limit("fresh", 100, 60).await);

        let (len, has_fresh) = {
            let map = state.in_memory.read().await;
            (map.len(), map.contains_key("fresh"))
        };
        assert_eq!(len, 1, "stale buckets must be pruned at the cap");
        assert!(has_fresh);
    }

    #[test]
    fn cooldown_marks_valkey_degraded_until_deadline() {
        let state = RateLimiterState::default();
        assert!(!state.valkey_degraded());
        state
            .valkey_cooldown_until
            .store(epoch_millis().saturating_add(60_000), Ordering::Relaxed);
        assert!(state.valkey_degraded());
        state.valkey_cooldown_until.store(0, Ordering::Relaxed);
        assert!(!state.valkey_degraded());
    }

    #[tokio::test]
    #[expect(
        clippy::expect_used,
        reason = "test-only lazy pool: a failure here is a test bug, not a production path"
    )]
    async fn valkey_failure_arms_cooldown_and_counts_degraded_event() {
        let pool = flora_core::PgPool::connect_lazy("postgresql://localhost/flora_test")
            .expect("test pool");
        let metrics = Arc::new(MetricsState::new(Arc::new(pool), false, true));
        let state = RateLimiterState::new(10, 60).with_metrics(Arc::clone(&metrics));

        assert!(!state.valkey_degraded());
        assert_eq!(metrics.ratelimit_valkey_fallbacks(), 0);

        state.record_valkey_failure(epoch_millis());
        assert!(state.valkey_degraded(), "failure must arm the cooldown");
        assert_eq!(metrics.ratelimit_valkey_fallbacks(), 1);

        // Two recorded failure events increment twice. The cooldown-skip
        // behavior is covered by the real-path test below.
        state.record_valkey_failure(epoch_millis());
        assert_eq!(metrics.ratelimit_valkey_fallbacks(), 2);
    }

    #[tokio::test]
    #[expect(
        clippy::expect_used,
        reason = "test-only lazy pool/client: a failure here is a test bug, not a production path"
    )]
    async fn check_rate_limit_counts_real_valkey_failure_and_skips_during_cooldown() {
        let pool = flora_core::PgPool::connect_lazy("postgresql://localhost/flora_test")
            .expect("test pool");
        let metrics = Arc::new(MetricsState::new(Arc::new(pool), false, true));
        // Lazy manager pointed at a closed port: the first EVAL fails at
        // command time (no server needed), exercising the production branch.
        let client = redis::Client::open("redis://127.0.0.1:1").expect("redis client");
        let manager = client
            .get_connection_manager_lazy(redis::aio::ConnectionManagerConfig::new())
            .expect("lazy connection manager");
        let state = RateLimiterState::with_optional_valkey(Some(manager), 100, 60)
            .with_metrics(Arc::clone(&metrics));

        // First call fails on Valkey, records one event, falls back to memory.
        assert!(state.check_rate_limit("real-failure", 100, 60).await);
        assert_eq!(metrics.ratelimit_valkey_fallbacks(), 1);
        assert!(state.valkey_degraded());

        // The cooldown skips Valkey, so this request is not a new event.
        assert!(state.check_rate_limit("real-failure", 100, 60).await);
        assert_eq!(
            metrics.ratelimit_valkey_fallbacks(),
            1,
            "requests skipped during cooldown must not increment the counter"
        );
    }

    #[test]
    fn valkey_failure_without_metrics_does_not_panic() {
        let state = RateLimiterState::default();
        state.record_valkey_failure(epoch_millis());
        assert!(state.valkey_degraded());
    }
}
