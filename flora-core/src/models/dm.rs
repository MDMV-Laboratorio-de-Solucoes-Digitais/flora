//! Direct-message models — 1:1 conversations scoped to an organization.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// A 1:1 direct-message conversation between two organization members.
///
/// Participants are stored ordered (`participant_a < participant_b`), so the
/// `(organization_id, participant_a, participant_b)` triple is unique and can
/// be used as the canonical get-or-create key.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DmConversation {
    /// Unique identifier.
    pub id: Uuid,
    /// Organization that owns the conversation.
    pub organization_id: Uuid,
    /// Lower-ordered participant user ID.
    pub participant_a: Uuid,
    /// Higher-ordered participant user ID.
    pub participant_b: Uuid,
    /// When `participant_a` last marked the conversation as read.
    #[serde(skip_serializing)]
    pub participant_a_last_read_at: Option<DateTime<Utc>>,
    /// When `participant_b` last marked the conversation as read.
    #[serde(skip_serializing)]
    pub participant_b_last_read_at: Option<DateTime<Utc>>,
    /// When the conversation was created.
    pub created_at: DateTime<Utc>,
    /// When the conversation was last updated.
    pub updated_at: DateTime<Utc>,
}

/// A conversation row enriched with the requesting user's peer and latest
/// message metadata.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DmConversationSummary {
    /// Conversation identifier.
    pub id: Uuid,
    /// The other participant's user ID.
    pub peer_id: Uuid,
    /// The other participant's display name.
    pub peer_name: String,
    /// The other participant's avatar URL, when set.
    pub peer_avatar_url: Option<String>,
    /// Preview text of the most recent message, when one exists.
    pub last_message_preview: Option<String>,
    /// Timestamp of the most recent message, when one exists.
    pub last_message_at: Option<DateTime<Utc>>,
    /// Number of peer messages newer than the actor's last read.
    pub unread_count: i64,
    /// When the conversation was last updated.
    pub updated_at: DateTime<Utc>,
}

/// A single message within a direct-message conversation.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DmMessage {
    /// Unique identifier.
    pub id: Uuid,
    /// Conversation this message belongs to.
    pub conversation_id: Uuid,
    /// Denormalized for fast tenant isolation checks.
    pub organization_id: Uuid,
    /// The user who sent the message.
    pub sender_id: Uuid,
    /// Text content of the message.
    pub content: String,
    /// When the message was created.
    pub created_at: DateTime<Utc>,
    /// When the message was last updated.
    pub updated_at: DateTime<Utc>,
}

impl DmMessage {
    /// Creates a new direct message.
    #[must_use]
    pub fn new(
        conversation_id: Uuid,
        organization_id: Uuid,
        sender_id: Uuid,
        content: &str,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            conversation_id,
            organization_id,
            sender_id,
            content: content.to_owned(),
            created_at: now,
            updated_at: now,
        }
    }
}
