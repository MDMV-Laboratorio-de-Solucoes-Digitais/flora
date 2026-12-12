//! Direct-message repository implementation using `PostgreSQL` + sqlx.

use async_trait::async_trait;
use sqlx::{FromRow, PgConnection, PgPool, Row};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::{DmAttachment, DmConversation, DmConversationSummary, DmMessage};
use crate::traits::DmRepository;

/// `PostgreSQL` implementation of the `DmRepository` trait.
#[derive(Debug)]
pub struct PgDmRepository {
    pool: PgPool,
}

impl PgDmRepository {
    /// Creates a new `PgDmRepository`.
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Returns the conversation for the given participant pair, creating it if
    /// needed, through an already tenant-bound transaction executor.
    ///
    /// The boolean is `true` only when this call inserted the conversation.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_or_create_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        self_id: Uuid,
        peer_id: Uuid,
    ) -> Result<(DmConversation, bool)> {
        let row = sqlx::query(
            "INSERT INTO dm_conversations (id, organization_id, participant_a, participant_b)
             VALUES ($1, $2, LEAST($3::uuid, $4::uuid), GREATEST($3::uuid, $4::uuid))
             ON CONFLICT (organization_id, participant_a, participant_b)
             DO UPDATE SET updated_at = dm_conversations.updated_at
             RETURNING id, organization_id, participant_a, participant_b,
                       participant_a_last_read_at, participant_b_last_read_at,
                       created_at, updated_at,
                       (xmax = 0) AS inserted",
        )
        .bind(Uuid::now_v7())
        .bind(org_id)
        .bind(self_id)
        .bind(peer_id)
        .fetch_one(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;

        let conversation = DmConversation::from_row(&row).map_err(Error::from_sqlx)?;
        let inserted = row
            .try_get::<bool, _>("inserted")
            .map_err(Error::from_sqlx)?;
        Ok((conversation, inserted))
    }

    /// Finds a conversation by ID when the given user participates in it,
    /// through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_for_participant_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<DmConversation>> {
        let conversation = sqlx::query_as::<_, DmConversation>(
            "SELECT id, organization_id, participant_a, participant_b,
                    participant_a_last_read_at, participant_b_last_read_at,
                    created_at, updated_at
             FROM dm_conversations
             WHERE organization_id = $1
               AND id = $2
               AND (participant_a = $3 OR participant_b = $3)",
        )
        .bind(org_id)
        .bind(conversation_id)
        .bind(user_id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(conversation)
    }

    /// Finds a conversation by `(organization_id, id)` without a participant
    /// filter, through an already tenant-bound transaction executor.
    ///
    /// Used by the read route to distinguish a missing/cross-tenant
    /// conversation (`404`) from a same-tenant non-participant (`403`).
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_in_org_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<Option<DmConversation>> {
        let conversation = sqlx::query_as::<_, DmConversation>(
            "SELECT id, organization_id, participant_a, participant_b,
                    participant_a_last_read_at, participant_b_last_read_at,
                    created_at, updated_at
             FROM dm_conversations
             WHERE organization_id = $1
               AND id = $2",
        )
        .bind(org_id)
        .bind(conversation_id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(conversation)
    }

    /// Marks the conversation as read for `user_id`, updating only that
    /// actor's column with `clock_timestamp()`, through an already
    /// tenant-bound transaction executor.
    ///
    /// Returns `true` when the row was updated. `false` means the conversation
    /// does not exist in the organization or the actor is not a participant.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails.
    pub async fn mark_read_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool> {
        let result = sqlx::query(
            "UPDATE dm_conversations
                SET participant_a_last_read_at =
                      CASE WHEN participant_a = $3 THEN clock_timestamp()
                           ELSE participant_a_last_read_at END,
                    participant_b_last_read_at =
                      CASE WHEN participant_b = $3 THEN clock_timestamp()
                           ELSE participant_b_last_read_at END
              WHERE organization_id = $1
                AND id = $2
                AND (participant_a = $3 OR participant_b = $3)",
        )
        .bind(org_id)
        .bind(conversation_id)
        .bind(user_id)
        .execute(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(result.rows_affected() == 1)
    }

    /// Sums the actor's unread peer messages across all conversations in the
    /// organization, through an already tenant-bound transaction executor.
    ///
    /// A conversation with no peer messages past the actor's last read
    /// contributes `0`; a NULL last read counts every peer message. The
    /// actor's own messages never count.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn total_unread_for_user_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        user_id: Uuid,
    ) -> Result<i64> {
        let total = sqlx::query_scalar::<_, i64>(
            "SELECT COALESCE(SUM((
                 SELECT COUNT(*)
                 FROM dm_messages m
                 WHERE m.conversation_id = c.id
                   AND m.organization_id = c.organization_id
                   AND m.sender_id = CASE WHEN c.participant_a = $2
                                          THEN c.participant_b
                                          ELSE c.participant_a END
                   AND (
                       CASE WHEN c.participant_a = $2
                            THEN c.participant_a_last_read_at
                            ELSE c.participant_b_last_read_at END IS NULL
                       OR m.created_at > CASE WHEN c.participant_a = $2
                                              THEN c.participant_a_last_read_at
                                              ELSE c.participant_b_last_read_at END
                   )
             )), 0)::bigint
             FROM dm_conversations c
             WHERE c.organization_id = $1
               AND (c.participant_a = $2 OR c.participant_b = $2)",
        )
        .bind(org_id)
        .bind(user_id)
        .fetch_one(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(total)
    }

    /// Lists a user's conversations with their peer and latest message,
    /// newest activity first, through an already tenant-bound transaction
    /// executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn list_for_user_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        user_id: Uuid,
    ) -> Result<Vec<DmConversationSummary>> {
        let conversations = sqlx::query_as::<_, DmConversationSummary>(
            "SELECT c.id,
                    CASE WHEN c.participant_a = $2 THEN c.participant_b ELSE c.participant_a END
                        AS peer_id,
                    COALESCE(NULLIF(TRIM(u.display_name), ''), u.email) AS peer_name,
                    u.avatar_url AS peer_avatar_url,
                    latest.content AS last_message_preview,
                    latest.created_at AS last_message_at,
                    COALESCE((
                        SELECT COUNT(*)
                        FROM dm_messages m
                        WHERE m.conversation_id = c.id
                          AND m.organization_id = c.organization_id
                          AND m.sender_id = CASE WHEN c.participant_a = $2
                                                 THEN c.participant_b
                                                 ELSE c.participant_a END
                          AND (
                              CASE WHEN c.participant_a = $2
                                   THEN c.participant_a_last_read_at
                                   ELSE c.participant_b_last_read_at END IS NULL
                              OR m.created_at > CASE WHEN c.participant_a = $2
                                                     THEN c.participant_a_last_read_at
                                                     ELSE c.participant_b_last_read_at END
                          )
                    ), 0)::bigint AS unread_count,
                    c.updated_at
             FROM dm_conversations c
             JOIN users u
               ON u.id = CASE WHEN c.participant_a = $2 THEN c.participant_b
                              ELSE c.participant_a END
             LEFT JOIN LATERAL (
                 SELECT content, created_at
                 FROM dm_messages
                 WHERE conversation_id = c.id AND organization_id = c.organization_id
                 ORDER BY created_at DESC, id DESC
                 LIMIT 1
             ) latest ON true
             WHERE c.organization_id = $1
               AND (c.participant_a = $2 OR c.participant_b = $2)
             ORDER BY c.updated_at DESC, c.id DESC",
        )
        .bind(org_id)
        .bind(user_id)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(conversations)
    }

    /// Lists the latest `limit` messages of a conversation in ascending
    /// timeline order, through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn list_messages_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
        limit: i64,
    ) -> Result<Vec<DmMessage>> {
        let limit = limit.clamp(1, 100);
        let messages = sqlx::query_as::<_, DmMessage>(
            "SELECT id, conversation_id, organization_id, sender_id, content,
                    attachment_name, attachment_mime, attachment_size_bytes,
                    attachment_checksum, attachment_path, created_at, updated_at
             FROM (
                 SELECT id, conversation_id, organization_id, sender_id, content,
                        attachment_name, attachment_mime, attachment_size_bytes,
                        attachment_checksum, attachment_path, created_at, updated_at
                 FROM dm_messages
                 WHERE conversation_id = $1 AND organization_id = $2
                 ORDER BY created_at DESC, id DESC
                 LIMIT $3
             ) sub
             ORDER BY created_at ASC, id ASC",
        )
        .bind(conversation_id)
        .bind(org_id)
        .bind(limit)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(messages)
    }

    /// Lists up to `limit` messages of a conversation ordered ascending by
    /// `created_at`, starting strictly after `after`, through an already
    /// tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn list_messages_after_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
        after: Uuid,
        limit: i64,
    ) -> Result<Vec<DmMessage>> {
        let limit = limit.clamp(1, 100);
        let messages = sqlx::query_as::<_, DmMessage>(
            "SELECT id, conversation_id, organization_id, sender_id, content,
                    attachment_name, attachment_mime, attachment_size_bytes,
                    attachment_checksum, attachment_path, created_at, updated_at
             FROM dm_messages
             WHERE conversation_id = $1 AND organization_id = $2 AND id > $3
             ORDER BY created_at ASC, id ASC
             LIMIT $4",
        )
        .bind(conversation_id)
        .bind(org_id)
        .bind(after)
        .bind(limit)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(messages)
    }

    /// Lists up to `limit` messages immediately before `before` (exclusive,
    /// `UUIDv7` timeline cursor), ascending by `created_at`/`id`, through an
    /// already tenant-bound transaction executor. Mirrors
    /// [`Self::list_messages_after_in_tx`] in the backward direction.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn list_messages_before_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
        before: Uuid,
        limit: i64,
    ) -> Result<Vec<DmMessage>> {
        let limit = limit.clamp(1, 100);
        let messages = sqlx::query_as::<_, DmMessage>(
            "SELECT id, conversation_id, organization_id, sender_id, content,
                    attachment_name, attachment_mime, attachment_size_bytes,
                    attachment_checksum, attachment_path, created_at, updated_at
             FROM (
                 SELECT id, conversation_id, organization_id, sender_id, content,
                        attachment_name, attachment_mime, attachment_size_bytes,
                        attachment_checksum, attachment_path, created_at, updated_at
                 FROM dm_messages
                 WHERE conversation_id = $1 AND organization_id = $2 AND id < $3
                 ORDER BY created_at DESC, id DESC
                 LIMIT $4
             ) sub
             ORDER BY created_at ASC, id ASC",
        )
        .bind(conversation_id)
        .bind(org_id)
        .bind(before)
        .bind(limit)
        .fetch_all(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(messages)
    }

    /// Persists a direct message and bumps its conversation's `updated_at`
    /// through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the insert or conversation update fails.
    pub async fn create_message_in_tx(
        executor: &mut PgConnection,
        message: &DmMessage,
    ) -> Result<DmMessage> {
        let created = sqlx::query_as::<_, DmMessage>(
            "INSERT INTO dm_messages
                 (id, conversation_id, organization_id, sender_id, content)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING id, conversation_id, organization_id, sender_id, content,
                       attachment_name, attachment_mime, attachment_size_bytes,
                       attachment_checksum, attachment_path, created_at, updated_at",
        )
        .bind(message.id)
        .bind(message.conversation_id)
        .bind(message.organization_id)
        .bind(message.sender_id)
        .bind(&message.content)
        .fetch_one(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;

        let _updated = sqlx::query(
            "UPDATE dm_conversations
             SET updated_at = NOW()
             WHERE id = $1 AND organization_id = $2",
        )
        .bind(message.conversation_id)
        .bind(message.organization_id)
        .execute(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;

        Ok(created)
    }

    /// Finds a direct message by ID scoped to its organization and conversation,
    /// through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the query fails.
    pub async fn find_message_by_id_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
        message_id: Uuid,
    ) -> Result<Option<DmMessage>> {
        let message = sqlx::query_as::<_, DmMessage>(
            "SELECT id, conversation_id, organization_id, sender_id, content,
                    attachment_name, attachment_mime, attachment_size_bytes,
                    attachment_checksum, attachment_path, created_at, updated_at
             FROM dm_messages
             WHERE id = $3 AND conversation_id = $2 AND organization_id = $1",
        )
        .bind(org_id)
        .bind(conversation_id)
        .bind(message_id)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        Ok(message)
    }

    /// Updates a direct message's content and `updated_at`, scoped to its
    /// organization and conversation, through an already tenant-bound
    /// transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails or the message does not exist.
    pub async fn update_message_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
        message_id: Uuid,
        content: &str,
    ) -> Result<DmMessage> {
        let updated = sqlx::query_as::<_, DmMessage>(
            "UPDATE dm_messages
             SET content = $4, updated_at = NOW()
             WHERE id = $3 AND conversation_id = $2 AND organization_id = $1
             RETURNING id, conversation_id, organization_id, sender_id, content,
                       attachment_name, attachment_mime, attachment_size_bytes,
                       attachment_checksum, attachment_path, created_at, updated_at",
        )
        .bind(org_id)
        .bind(conversation_id)
        .bind(message_id)
        .bind(content)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::MessageNotFound(message_id.to_string()))?;
        Ok(updated)
    }

    /// Stores (or replaces) the attachment metadata of an authored message,
    /// through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails or the message does not exist.
    pub async fn set_attachment_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
        message_id: Uuid,
        attachment: &DmAttachment,
    ) -> Result<DmMessage> {
        let updated = sqlx::query_as::<_, DmMessage>(
            "UPDATE dm_messages
             SET attachment_name = $4,
                 attachment_mime = $5,
                 attachment_size_bytes = $6,
                 attachment_checksum = $7,
                 attachment_path = $8,
                 updated_at = NOW()
             WHERE id = $3 AND conversation_id = $2 AND organization_id = $1
             RETURNING id, conversation_id, organization_id, sender_id, content,
                       attachment_name, attachment_mime, attachment_size_bytes,
                       attachment_checksum, attachment_path, created_at, updated_at",
        )
        .bind(org_id)
        .bind(conversation_id)
        .bind(message_id)
        .bind(&attachment.name)
        .bind(&attachment.mime)
        .bind(attachment.size_bytes)
        .bind(&attachment.checksum)
        .bind(&attachment.storage_path)
        .fetch_optional(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?
        .ok_or_else(|| Error::MessageNotFound(message_id.to_string()))?;
        Ok(updated)
    }

    /// Deletes a direct message scoped to its organization and conversation,
    /// through an already tenant-bound transaction executor.
    ///
    /// # Errors
    ///
    /// Returns an error when the delete fails or the message does not exist.
    pub async fn delete_message_in_tx(
        executor: &mut PgConnection,
        org_id: Uuid,
        conversation_id: Uuid,
        message_id: Uuid,
    ) -> Result<()> {
        let result = sqlx::query(
            "DELETE FROM dm_messages
             WHERE id = $3 AND conversation_id = $2 AND organization_id = $1",
        )
        .bind(org_id)
        .bind(conversation_id)
        .bind(message_id)
        .execute(&mut *executor)
        .await
        .map_err(Error::from_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(Error::MessageNotFound(message_id.to_string()));
        }
        Ok(())
    }
}

#[async_trait]
impl DmRepository for PgDmRepository {
    async fn find_or_create(
        &self,
        org_id: Uuid,
        self_id: Uuid,
        peer_id: Uuid,
    ) -> Result<(DmConversation, bool)> {
        let mut conn = self.pool.acquire().await.map_err(Error::from_sqlx)?;
        Self::find_or_create_in_tx(&mut conn, org_id, self_id, peer_id).await
    }

    async fn find_for_participant(
        &self,
        org_id: Uuid,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<DmConversation>> {
        let mut conn = self.pool.acquire().await.map_err(Error::from_sqlx)?;
        Self::find_for_participant_in_tx(&mut conn, org_id, conversation_id, user_id).await
    }

    async fn list_for_user(
        &self,
        org_id: Uuid,
        user_id: Uuid,
    ) -> Result<Vec<DmConversationSummary>> {
        let mut conn = self.pool.acquire().await.map_err(Error::from_sqlx)?;
        Self::list_for_user_in_tx(&mut conn, org_id, user_id).await
    }

    async fn list_messages(
        &self,
        org_id: Uuid,
        conversation_id: Uuid,
        limit: i64,
    ) -> Result<Vec<DmMessage>> {
        let mut conn = self.pool.acquire().await.map_err(Error::from_sqlx)?;
        Self::list_messages_in_tx(&mut conn, org_id, conversation_id, limit).await
    }

    async fn create_message(&self, message: DmMessage) -> Result<DmMessage> {
        let mut conn = self.pool.acquire().await.map_err(Error::from_sqlx)?;
        Self::create_message_in_tx(&mut conn, &message).await
    }
}
