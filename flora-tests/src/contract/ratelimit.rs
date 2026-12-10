//! Contract tests for the Valkey-backed rate limiter.
//!
//! These tests exercise the real `EVAL` path against a running Valkey/Redis
//! (compose profile `realtime`, CI service `valkey`). They are `#[ignore]` so
//! the default `cargo test --workspace` stays dependency-free; the CI leg
//! `contract::ratelimit::db_` runs them with `VALKEY_URL` set and fails closed
//! when the URL is missing.

#[cfg(test)]
mod db_ratelimit {
    use anyhow::{Context, Result, ensure};
    use flora_api::middleware::rate_limit::RateLimiterState;
    use redis::aio::ConnectionManager;
    use std::{env, time::Duration};
    use uuid::Uuid;

    fn valkey_url() -> Result<String> {
        env::var("VALKEY_URL").context(
            "VALKEY_URL must be set for contract::ratelimit (compose profile `realtime` or a CI service)",
        )
    }

    async fn manager(url: &str) -> Result<ConnectionManager> {
        let client = redis::Client::open(url).context("invalid VALKEY_URL")?;
        client
            .get_connection_manager()
            .await
            .context("cannot connect to Valkey")
    }

    async fn delete(manager: &ConnectionManager, key: &str) -> Result<()> {
        let mut manager = manager.clone();
        let _: i64 = redis::cmd("DEL").arg(key).query_async(&mut manager).await?;
        Ok(())
    }

    async fn ttl(manager: &ConnectionManager, key: &str) -> Result<i64> {
        let mut manager = manager.clone();
        Ok(redis::cmd("TTL").arg(key).query_async(&mut manager).await?)
    }

    #[tokio::test]
    #[ignore = "requires Valkey; run with VALKEY_URL and --ignored"]
    async fn db_redis_rate_limit_denies_after_limit_and_sets_ttl() -> Result<()> {
        let url = valkey_url()?;
        let connection = manager(&url).await?;
        let limiter = RateLimiterState::with_optional_valkey(Some(connection.clone()), 100, 60);
        let key = format!("test:{}", Uuid::now_v7());
        let redis_key = format!("ratelimit:{key}");
        delete(&connection, &redis_key).await?;

        ensure!(limiter.check_rate_limit(&key, 3, 60).await);
        ensure!(limiter.check_rate_limit(&key, 3, 60).await);
        ensure!(limiter.check_rate_limit(&key, 3, 60).await);
        ensure!(
            !limiter.check_rate_limit(&key, 3, 60).await,
            "the fourth request must be denied"
        );

        let remaining = ttl(&connection, &redis_key).await?;
        ensure!(
            (1..=60).contains(&remaining),
            "counter must carry a window-bounded TTL, got {remaining}"
        );

        delete(&connection, &redis_key).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Valkey; run with VALKEY_URL and --ignored"]
    async fn db_redis_rate_limit_recovers_after_window() -> Result<()> {
        let url = valkey_url()?;
        let connection = manager(&url).await?;
        let limiter = RateLimiterState::with_optional_valkey(Some(connection.clone()), 100, 60);
        let key = format!("test:{}", Uuid::now_v7());
        let redis_key = format!("ratelimit:{key}");
        delete(&connection, &redis_key).await?;

        ensure!(limiter.check_rate_limit(&key, 1, 1).await);
        ensure!(
            !limiter.check_rate_limit(&key, 1, 1).await,
            "second request inside the window must be denied"
        );

        tokio::time::sleep(Duration::from_millis(1_200)).await;
        ensure!(
            limiter.check_rate_limit(&key, 1, 1).await,
            "a new window must allow the key again"
        );

        delete(&connection, &redis_key).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Valkey; run with VALKEY_URL and --ignored"]
    async fn db_redis_rate_limit_keeps_keys_isolated() -> Result<()> {
        let url = valkey_url()?;
        let connection = manager(&url).await?;
        let limiter = RateLimiterState::with_optional_valkey(Some(connection.clone()), 100, 60);
        let first = format!("test:{}", Uuid::now_v7());
        let second = format!("test:{}", Uuid::now_v7());
        let first_key = format!("ratelimit:{first}");
        let second_key = format!("ratelimit:{second}");
        delete(&connection, &first_key).await?;
        delete(&connection, &second_key).await?;

        ensure!(limiter.check_rate_limit(&first, 1, 60).await);
        ensure!(!limiter.check_rate_limit(&first, 1, 60).await);
        ensure!(
            limiter.check_rate_limit(&second, 1, 60).await,
            "a different key must keep its own budget"
        );

        delete(&connection, &first_key).await?;
        delete(&connection, &second_key).await?;
        Ok(())
    }
}
