//! In-process realtime event hub for single-node delivery (cycle 015-A).
//!
//! Postgres remains authoritative; this hub provides best-effort fanout to
//! connected WebSocket clients on the same node.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use uuid::Uuid;

/// Capacity of the broadcast channel. Slow/lagging receivers may miss events and
/// must recover via REST catch-up.
pub const HUB_CAPACITY: usize = 256;

/// Canonical realtime event kinds for persisted messages.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum RealtimeEvent {
    /// A new message was persisted.
    NewMessage {
        /// Channel where the message was created.
        channel_id: Uuid,
        /// Canonical message payload.
        message: MessageEventPayload,
    },
    /// An existing message was edited.
    MessageUpdated {
        /// Channel where the message was edited.
        channel_id: Uuid,
        /// Canonical message payload.
        message: MessageEventPayload,
    },
    /// A message was soft-deleted.
    MessageDeleted {
        /// Channel where the message was deleted.
        channel_id: Uuid,
        /// Canonical message payload.
        message: MessageEventPayload,
    },
    /// A new direct message was persisted.
    NewDirectMessage {
        /// Conversation where the message was created.
        conversation_id: Uuid,
        /// Canonical direct-message payload.
        message: DmMessageEventPayload,
    },
    /// An existing direct message was edited.
    DirectMessageUpdated {
        /// Conversation where the message was edited.
        conversation_id: Uuid,
        /// Canonical direct-message payload.
        message: DmMessageEventPayload,
    },
    /// A direct message was soft-deleted.
    DirectMessageDeleted {
        /// Conversation where the message was deleted.
        conversation_id: Uuid,
        /// Canonical direct-message payload.
        message: DmMessageEventPayload,
    },
    /// A user's presence changed (best-effort, in-process only).
    ///
    /// Published when a user's first WebSocket connection opens (`online = true`)
    /// and when their last connection closes (`online = false`). Counts are
    /// per-node and best-effort; Postgres is not authoritative for presence.
    PresenceChanged {
        /// User whose presence changed.
        user_id: Uuid,
        /// Whether the user is now online.
        online: bool,
    },
}

/// Canonical direct-message payload carried by realtime events (aligned with REST).
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct DmMessageEventPayload {
    /// Message ID.
    pub id: String,
    /// Conversation ID.
    pub conversation_id: String,
    /// Sender user ID.
    pub sender_id: String,
    /// Sender public display name (or email fallback).
    #[serde(default)]
    pub sender_name: Option<String>,
    /// Sender avatar URL.
    #[serde(default)]
    pub sender_avatar_url: Option<String>,
    /// Message content.
    pub content: String,
    /// Attachment file name, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_name: Option<String>,
    /// Attachment MIME type, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_mime: Option<String>,
    /// Attachment size in bytes, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_size_bytes: Option<i64>,
    /// RFC3339 creation timestamp.
    pub created_at: String,
    /// RFC3339 update timestamp.
    pub updated_at: String,
}

/// Canonical message payload carried by realtime events (aligned with REST).
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct MessageEventPayload {
    /// Message ID.
    pub id: String,
    /// Channel ID.
    pub channel_id: String,
    /// Sender user ID.
    pub sender_id: String,
    /// Sender public display name (or email fallback).
    #[serde(default)]
    pub sender_name: Option<String>,
    /// Sender avatar URL.
    #[serde(default)]
    pub sender_avatar_url: Option<String>,
    /// Message content.
    pub content: String,
    /// Thread/reply parent ID.
    pub thread_id: Option<String>,
    /// Whether edited.
    pub is_edited: bool,
    /// RFC3339 creation timestamp.
    pub created_at: String,
    /// RFC3339 update timestamp.
    pub updated_at: String,
}

/// Resolve the public display name for a message author.
///
/// Prefers trimmed `display_name`, falls back to trimmed `email`, and returns
/// `None` when both are blank.
#[must_use]
pub fn resolve_sender_name(display_name: &str, email: &str) -> Option<String> {
    let name = display_name.trim();
    if !name.is_empty() {
        return Some(name.to_string());
    }
    let mail = email.trim();
    if !mail.is_empty() {
        return Some(mail.to_string());
    }
    None
}

/// Subscription target an envelope is addressed to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HubTarget {
    /// A channel subscription.
    Channel(Uuid),
    /// A direct-message conversation subscription.
    Conversation(Uuid),
    /// An organization-wide broadcast (delivered to every socket in the org).
    Organization,
}

/// This process's stable hub identity, stamped on every locally-originated
/// envelope so the multi-node relay can suppress its own echoes (spec 224).
#[must_use]
pub fn node_id() -> Uuid {
    static NODE_ID: OnceLock<Uuid> = OnceLock::new();
    *NODE_ID.get_or_init(Uuid::now_v7)
}

/// Envelope published through the in-process hub and, when messaging is
/// enabled, relayed to peer nodes over Valkey (spec 224).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HubEnvelope {
    /// Organization scope for tenant isolation.
    pub organization_id: Uuid,
    /// Subscription target.
    pub target: HubTarget,
    /// Event payload.
    pub event: RealtimeEvent,
    /// Process that originated this envelope (echo suppression for relay).
    pub origin: Uuid,
}

impl HubEnvelope {
    /// Creates a new channel-scoped hub envelope.
    #[must_use]
    pub fn new(organization_id: Uuid, channel_id: Uuid, event: RealtimeEvent) -> Self {
        Self {
            organization_id,
            target: HubTarget::Channel(channel_id),
            event,
            origin: node_id(),
        }
    }

    /// Creates a new conversation-scoped hub envelope.
    #[must_use]
    pub fn for_conversation(
        organization_id: Uuid,
        conversation_id: Uuid,
        event: RealtimeEvent,
    ) -> Self {
        Self {
            organization_id,
            target: HubTarget::Conversation(conversation_id),
            event,
            origin: node_id(),
        }
    }

    /// Creates a new organization-scoped hub envelope.
    #[must_use]
    pub fn for_org(organization_id: Uuid, event: RealtimeEvent) -> Self {
        Self {
            organization_id,
            target: HubTarget::Organization,
            event,
            origin: node_id(),
        }
    }
}

/// Whether this envelope originated in this process (relay-out predicate).
#[must_use]
pub fn originates_here(envelope: &HubEnvelope) -> bool {
    envelope.origin == node_id()
}

/// Whether this envelope originated in another process (relay-in predicate).
#[must_use]
pub fn originates_elsewhere(envelope: &HubEnvelope) -> bool {
    envelope.origin != node_id()
}

/// Creates a new realtime hub sender.
#[must_use]
pub fn create_hub() -> broadcast::Sender<HubEnvelope> {
    let (tx, _rx) = broadcast::channel(HUB_CAPACITY);
    tx
}

/// Publishes an event to the hub (best-effort; no subscribers is not an error).
pub fn publish(tx: &broadcast::Sender<HubEnvelope>, envelope: HubEnvelope) {
    let _ = tx.send(envelope);
}

/// Tracks live WebSocket connections per user for best-effort presence.
///
/// Counts are in-process and per-node: a restart clears them, and Postgres is
/// never authoritative for presence. `enter` and `leave` report only the 0->1
/// and 1->0 transitions so callers publish at most one event per transition.
#[derive(Debug, Default)]
pub struct PresenceTracker {
    counts: Mutex<HashMap<Uuid, usize>>,
}

impl PresenceTracker {
    /// Records a new connection for `user`.
    ///
    /// Returns `true` only on the 0->1 transition.
    #[must_use]
    pub fn enter(&self, user: Uuid) -> bool {
        let mut counts = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        let count = counts.entry(user).or_insert(0);
        *count += 1;
        let changed = *count == 1;
        drop(counts);
        changed
    }

    /// Records a closed connection for `user`.
    ///
    /// Returns `true` only on the 1->0 transition.
    #[must_use]
    pub fn leave(&self, user: Uuid) -> bool {
        let mut counts = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(count) = counts.get_mut(&user) else {
            return false;
        };
        *count -= 1;
        let changed = *count == 0;
        if changed {
            let _ = counts.remove(&user);
        }
        drop(counts);
        changed
    }

    /// Returns whether `user` currently has at least one live connection.
    #[must_use]
    pub fn is_online(&self, user: Uuid) -> bool {
        let counts = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        let online = counts.get(&user).is_some_and(|count| *count > 0);
        drop(counts);
        online
    }
}

#[cfg(test)]
mod tests {
    use super::{
        HubEnvelope, HubTarget, MessageEventPayload, PresenceTracker, RealtimeEvent, Uuid, node_id,
        originates_elsewhere, originates_here, resolve_sender_name,
    };

    #[test]
    fn resolve_sender_name_prefers_trimmed_display_name() {
        assert_eq!(
            resolve_sender_name("  Alice Admin  ", "alice@acme.test"),
            Some("Alice Admin".to_string())
        );
    }

    #[test]
    fn resolve_sender_name_falls_back_to_email_or_none() {
        assert_eq!(
            resolve_sender_name("   ", "  bob@acme.test  "),
            Some("bob@acme.test".to_string())
        );
        assert_eq!(resolve_sender_name("   ", "  "), None);
    }

    #[test]
    fn presence_reports_only_first_and_last_connection() {
        let tracker = PresenceTracker::default();
        let user = Uuid::now_v7();

        assert!(tracker.enter(user));
        assert!(!tracker.enter(user));
        assert!(!tracker.leave(user));
        assert!(tracker.leave(user));
        assert!(!tracker.leave(user));
    }

    fn sample_message_envelope() -> HubEnvelope {
        let org_id = Uuid::now_v7();
        let channel_id = Uuid::now_v7();
        HubEnvelope::new(
            org_id,
            channel_id,
            RealtimeEvent::NewMessage {
                channel_id,
                message: MessageEventPayload {
                    id: Uuid::now_v7().to_string(),
                    channel_id: channel_id.to_string(),
                    sender_id: Uuid::now_v7().to_string(),
                    sender_name: Some("Alice".to_string()),
                    sender_avatar_url: None,
                    content: "hello relay".to_string(),
                    thread_id: None,
                    is_edited: false,
                    created_at: "2026-12-13T00:00:00Z".to_string(),
                    updated_at: "2026-12-13T00:00:00Z".to_string(),
                },
            },
        )
    }

    #[test]
    fn envelope_serde_round_trip_preserves_message_and_origin() {
        let env = sample_message_envelope();
        let json = serde_json::to_string(&env).unwrap_or_default();
        let back: HubEnvelope = serde_json::from_str(&json).unwrap_or_else(|_| {
            HubEnvelope::for_org(
                env.organization_id,
                RealtimeEvent::PresenceChanged {
                    user_id: env.organization_id,
                    online: false,
                },
            )
        });
        assert_eq!(back.organization_id, env.organization_id);
        assert_eq!(back.target, env.target);
        assert_eq!(back.origin, env.origin);
        assert!(matches!(back.event, RealtimeEvent::NewMessage { .. }));
        assert!(json.contains("NewMessage"), "json: {json}");
    }

    #[test]
    fn envelope_serde_round_trip_preserves_presence() {
        let user_id = Uuid::now_v7();
        let env = HubEnvelope::for_org(
            Uuid::now_v7(),
            RealtimeEvent::PresenceChanged {
                user_id,
                online: true,
            },
        );
        let json = serde_json::to_string(&env).unwrap_or_default();
        let back: HubEnvelope = serde_json::from_str(&json).unwrap_or_else(|_| {
            HubEnvelope::for_org(
                env.organization_id,
                RealtimeEvent::PresenceChanged {
                    user_id: env.organization_id,
                    online: false,
                },
            )
        });
        assert_eq!(back.target, HubTarget::Organization);
        assert!(matches!(
            back.event,
            RealtimeEvent::PresenceChanged {
                user_id: routed,
                online: true
            } if routed == user_id
        ));
    }

    #[test]
    fn origin_predicates_partition_local_and_remote() {
        let mut env = sample_message_envelope();
        assert!(originates_here(&env));
        assert!(!originates_elsewhere(&env));
        env.origin = Uuid::now_v7();
        if env.origin == node_id() {
            env.origin = Uuid::now_v7();
        }
        assert!(!originates_here(&env));
        assert!(originates_elsewhere(&env));
    }

    #[test]
    fn presence_is_online_reflects_active_connections() {
        let tracker = PresenceTracker::default();
        let user = Uuid::now_v7();
        let other = Uuid::now_v7();

        assert!(!tracker.is_online(user));
        assert!(tracker.enter(user));
        assert!(tracker.is_online(user));
        assert!(!tracker.enter(user));
        assert!(tracker.is_online(user));

        assert!(!tracker.leave(user));
        assert!(tracker.is_online(user));
        assert!(tracker.leave(user));
        assert!(!tracker.is_online(user));
        assert!(!tracker.is_online(other));
    }
}
