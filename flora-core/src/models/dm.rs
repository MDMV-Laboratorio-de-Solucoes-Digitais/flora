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

/// Metadata of the single optional attachment carried by a direct message.
///
/// The bytes live in the storage provider; this struct is the input of the
/// repository write and the shape returned by the storage service.
#[derive(Debug, Clone)]
pub struct DmAttachment {
    /// Original (sanitized) file name.
    pub name: String,
    /// Detected/declared MIME type.
    pub mime: String,
    /// Size in bytes.
    pub size_bytes: i64,
    /// SHA-256 hex checksum of the stored bytes.
    pub checksum: String,
    /// Relative storage path.
    pub storage_path: String,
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
    /// Attachment file name, when the message carries one.
    pub attachment_name: Option<String>,
    /// Attachment MIME type, when the message carries one.
    pub attachment_mime: Option<String>,
    /// Attachment size in bytes, when the message carries one.
    pub attachment_size_bytes: Option<i64>,
    /// Attachment SHA-256 checksum, when the message carries one.
    pub attachment_checksum: Option<String>,
    /// Attachment storage path, when the message carries one.
    pub attachment_path: Option<String>,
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
            attachment_name: None,
            attachment_mime: None,
            attachment_size_bytes: None,
            attachment_checksum: None,
            attachment_path: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Returns the attachment metadata, when present.
    #[must_use]
    pub fn attachment(&self) -> Option<DmAttachment> {
        Some(DmAttachment {
            name: self.attachment_name.clone()?,
            mime: self.attachment_mime.clone()?,
            size_bytes: self.attachment_size_bytes?,
            checksum: self.attachment_checksum.clone()?,
            storage_path: self.attachment_path.clone()?,
        })
    }
}
