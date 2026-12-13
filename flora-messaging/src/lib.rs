//! Flora Messaging - Real-time messaging with Valkey Pub/Sub
//! Uses Valkey Pub/Sub for real-time channel communication.
//!
//! ## Performance Targets
//!
//! - WebSocket delivery: < 500ms (p95)
//! - Fan-out per message: < 500ms (p95)
//!
//! When targets are exceeded, warning-level tracing events are emitted.
#![allow(
    clippy::multiple_crate_versions,
    reason = "transitive dependency overrides"
)]
use flora_core::{Error, Result};
use futures::StreamExt as _;
use redis::aio::ConnectionManager;
use std::fmt;
use tokio::sync::mpsc;
use uuid::Uuid;

/// Topic for serialized hub envelopes between API nodes (spec 224).
pub const HUB_TOPIC: &str = "flora:hub:v1";

/// Target latency for WebSocket message delivery in milliseconds (p95).
pub const WEBSOCKET_LATENCY_TARGET_MS: u64 = 500;

/// Target latency for fan-out per message in milliseconds (p95).
pub const FANOUT_LATENCY_TARGET_MS: u64 = 500;

/// Messaging service for real-time communication via Valkey Pub/Sub.
pub struct MessagingService {
    redis: ConnectionManager,
    /// Retained client for pub/sub subscriptions; `None` on the
    /// manager-only constructor (subscribe then errors).
    client: Option<redis::Client>,
}

impl fmt::Debug for MessagingService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MessagingService")
            .field("redis", &"<ConnectionManager>")
            .field("client", &"<Client>")
            .finish()
    }
}

impl MessagingService {
    /// Creates a new `MessagingService` with the given Valkey connection manager.
    #[must_use]
    pub const fn new(redis: ConnectionManager) -> Self {
        Self {
            redis,
            client: None,
        }
    }

    /// Creates a service that can also subscribe (multi-node hub relay,
    /// spec 224) by retaining the client its manager came from.
    #[must_use]
    pub const fn with_client(redis: ConnectionManager, client: redis::Client) -> Self {
        Self {
            redis,
            client: Some(client),
        }
    }

    /// Publishes a serialized hub envelope payload to [`HUB_TOPIC`].
    ///
    /// # Errors
    ///
    /// Returns an error if the publish command fails.
    pub async fn publish_hub(&self, payload: &str) -> Result<()> {
        let mut conn = self.redis.clone();
        let _count: i32 = redis::cmd("PUBLISH")
            .arg(HUB_TOPIC)
            .arg(payload)
            .query_async(&mut conn)
            .await
            .map_err(|e| Error::Messaging(e.to_string()))?;
        tracing::debug!(bytes = payload.len(), "Hub envelope published to Valkey");
        Ok(())
    }

    /// Subscribes to [`HUB_TOPIC`] and streams payloads over a channel.
    ///
    /// The returned receiver ends when the subscription drops or the
    /// receiver is dropped. Callers that need resilience reconnect by
    /// calling this again (the relay does, with backoff).
    ///
    /// # Errors
    ///
    /// Returns an error when the service was built without a client or the
    /// pub/sub connection cannot be established.
    pub async fn subscribe_hub(&self) -> Result<mpsc::Receiver<String>> {
        let Some(client) = self.client.clone() else {
            return Err(Error::Internal(
                "MessagingService has no retained client for subscribe".to_owned(),
            ));
        };
        let mut pubsub = client
            .get_async_pubsub()
            .await
            .map_err(|e| Error::Messaging(e.to_string()))?;
        pubsub
            .subscribe(HUB_TOPIC)
            .await
            .map_err(|e| Error::Messaging(e.to_string()))?;
        let (tx, rx) = mpsc::channel(256);
        let _pump = tokio::spawn(async move {
            let mut stream = pubsub.on_message();
            while let Some(msg) = stream.next().await {
                if let Ok(payload) = msg.get_payload::<String>()
                    && tx.send(payload).await.is_err()
                {
                    break;
                }
            }
        });
        Ok(rx)
    }

    /// Publishes a message to the channel's Pub/Sub topic via Valkey.
    ///
    /// Measures publish latency and emits a warning if the operation
    /// exceeds [`FANOUT_LATENCY_TARGET_MS`].
    ///
    /// # Errors
    ///
    /// Returns an error if the message could not be serialized or published.
    pub async fn publish(&self, msg: Message) -> Result<()> {
        let start = tokio::time::Instant::now();

        let payload = serde_json::to_string(&msg).map_err(|e| Error::Internal(e.to_string()))?;
        let channel = channel_topic(&msg);

        let mut conn = self.redis.clone();
        let _count: i32 = redis::cmd("PUBLISH")
            .arg(&channel)
            .arg(&payload)
            .query_async(&mut conn)
            .await
            .map_err(|e| Error::Messaging(e.to_string()))?;

        let elapsed = start.elapsed();
        let elapsed_ms = elapsed.as_millis();

        tracing::debug!(
            channel_id = %msg.channel_id,
            org_id = %msg.organization_id,
            sender_id = %msg.sender_id,
            elapsed_ms = %elapsed_ms,
            "Message published to Valkey"
        );

        if elapsed_ms > u128::from(FANOUT_LATENCY_TARGET_MS) {
            tracing::warn!(
                channel_id = %msg.channel_id,
                org_id = %msg.organization_id,
                elapsed_ms = %elapsed_ms,
                target_ms = FANOUT_LATENCY_TARGET_MS,
                "Fan-out latency exceeded target"
            );
        }

        if elapsed_ms > u128::from(WEBSOCKET_LATENCY_TARGET_MS) {
            tracing::warn!(
                channel_id = %msg.channel_id,
                org_id = %msg.organization_id,
                elapsed_ms = %elapsed_ms,
                target_ms = WEBSOCKET_LATENCY_TARGET_MS,
                "WebSocket delivery latency exceeded target"
            );
        }

        Ok(())
    }
}

/// A message published to a channel.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Message {
    /// The channel this message was sent to.
    pub channel_id: Uuid,
    /// The organization that owns this channel.
    pub organization_id: Uuid,
    /// The user who sent this message.
    pub sender_id: Uuid,
    /// The text content of the message.
    pub content: String,
    /// Optional thread ID for threaded replies.
    pub thread_id: Option<Uuid>,
}

/// Pub/Sub topic for a message, always prefixed by its tenant.
///
/// A topic without the organization would let one tenant's subscriber receive
/// another tenant's events, so the prefix is part of the isolation contract.
#[must_use]
pub fn channel_topic(msg: &Message) -> String {
    format!("org:{}:channel:{}", msg.organization_id, msg.channel_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_topic_is_tenant_prefixed() {
        let org = Uuid::now_v7();
        let channel = Uuid::now_v7();
        let msg = Message {
            channel_id: channel,
            organization_id: org,
            sender_id: Uuid::now_v7(),
            content: "hello".to_string(),
            thread_id: None,
        };
        assert_eq!(channel_topic(&msg), format!("org:{org}:channel:{channel}"));
    }

    #[tokio::test]
    #[ignore = "requires a reachable Valkey via FLORA_TEST_VALKEY_URL"]
    async fn hub_publish_subscribe_roundtrip_between_services() {
        assert!(
            std::env::var("FLORA_TEST_VALKEY_URL").is_ok(),
            "set FLORA_TEST_VALKEY_URL to a reachable Valkey for this ignored test"
        );
        let url = std::env::var("FLORA_TEST_VALKEY_URL").unwrap_or_default();
        let client_a = redis::Client::open(url.clone());
        assert!(client_a.is_ok(), "failed to open Valkey client A");
        let Ok(client_a) = client_a else { return };
        let client_b = redis::Client::open(url);
        assert!(client_b.is_ok(), "failed to open Valkey client B");
        let Ok(client_b) = client_b else { return };
        let manager_a = client_a.get_connection_manager().await;
        assert!(manager_a.is_ok(), "failed to build connection manager A");
        let Ok(manager_a) = manager_a else { return };
        let manager_b = client_b.get_connection_manager().await;
        assert!(manager_b.is_ok(), "failed to build connection manager B");
        let Ok(manager_b) = manager_b else { return };
        let service_a = MessagingService::with_client(manager_a, client_a);
        let service_b = MessagingService::with_client(manager_b, client_b);

        let subscribed = service_b.subscribe_hub().await;
        assert!(subscribed.is_ok(), "failed to subscribe service B");
        let Ok(mut rx) = subscribed else { return };
        let published = service_a.publish_hub("hello-hub-relay").await;
        assert!(published.is_ok(), "failed to publish from service A");
        let received = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv()).await;
        assert!(matches!(received, Ok(Some(payload)) if payload == "hello-hub-relay"));
    }
}
