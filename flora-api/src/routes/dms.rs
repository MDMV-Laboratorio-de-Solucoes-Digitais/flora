//! Direct-message routes for 1:1 conversations.
//!
//! Conversations are scoped to the session organization and restricted to their
//! two participants. Handlers run inside a tenant transaction and reuse the same
//! `422`/`403` conventions as the channel routes.

use std::collections::{HashMap, HashSet};

use axum::{
    Router,
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{Json, Response},
    routing::{delete, get, patch, post},
};
use futures::TryStreamExt;
use serde::{Deserialize, Serialize};
use tokio_util::io::{ReaderStream, StreamReader};
use uuid::Uuid;

use flora_core::error::{Error, Result};
use flora_core::models::{
    DmConversation, DmConversationSummary, DmMessage, Notification, NotificationType, User,
};
use flora_core::repositories::{PgDmRepository, PgNotificationRepository, PgUserRepository};
use flora_core::rls::{TenantTx, begin_tenant};
use sqlx::PgConnection;

use crate::AppState;
use crate::extractors::AuthExtractor;
use crate::realtime::{
    self, DmMessageEventPayload, HubEnvelope, RealtimeEvent, resolve_sender_name,
};
use crate::tenant::{ensure_any_permission_in_tx, ensure_user_in_org_in_tx};

// 186: lists are the canonical policy slices (181 channel lists reused for
// DMs; authorship rules stay at the call sites below).
use flora_core::models::role::policy::{
    FILE_WRITE as DM_ATTACH_PERMISSIONS, MESSAGE_DELETE as DM_DELETE_PERMISSIONS,
    MESSAGE_EDIT as DM_EDIT_PERMISSIONS, MESSAGE_WRITE as DM_WRITE_PERMISSIONS,
};

/// Query params for listing direct messages.
#[derive(Debug, Deserialize)]
pub struct ListDmMessagesQuery {
    /// Maximum number of messages to return (default 50, clamped to 1..=100).
    pub limit: Option<i64>,
    /// When set, only messages with an id greater than this UUID are returned.
    pub after: Option<String>,
    /// When set, only messages immediately before this UUID are returned.
    /// Mutually exclusive with `after`.
    pub before: Option<String>,
}

/// Request body for opening a conversation.
#[derive(Debug, Deserialize)]
pub struct CreateDmRequest {
    /// The other participant's user ID.
    pub user_id: Uuid,
}

/// Request body for sending a direct message.
#[derive(Debug, Deserialize)]
pub struct CreateDmMessageRequest {
    /// The message content.
    pub content: String,
}

/// Request body for editing a direct message.
#[derive(Debug, Deserialize)]
pub struct UpdateDmMessageRequest {
    /// The new message content.
    pub content: String,
}

/// A conversation entry in the user's direct-message list.
#[derive(Debug, Serialize)]
pub struct DmConversationSummaryResponse {
    /// Conversation ID.
    pub id: String,
    /// The other participant's user ID.
    pub peer_id: String,
    /// The other participant's display name (or email fallback).
    pub peer_name: String,
    /// The other participant's avatar URL, if any.
    pub peer_avatar_url: Option<String>,
    /// Preview of the latest message, if any.
    pub last_message_preview: Option<String>,
    /// Timestamp of the latest message, if any.
    pub last_message_at: Option<String>,
    /// Number of peer messages newer than the session user's last read.
    pub unread_count: i64,
    /// When the conversation was last updated.
    pub updated_at: String,
}

/// Response for the user's direct-message list.
#[derive(Debug, Serialize)]
pub struct DmConversationListResponse {
    /// The user's conversations.
    pub conversations: Vec<DmConversationSummaryResponse>,
}

/// Response for the session user's total unread direct messages.
#[derive(Debug, Serialize)]
pub struct DmUnreadCountResponse {
    /// Total peer messages newer than the user's last read, across conversations.
    pub unread_count: i64,
}

/// Response for a conversation peer's current presence snapshot.
#[derive(Debug, Serialize)]
pub struct DmPresenceResponse {
    /// The other participant's user ID.
    pub user_id: String,
    /// Whether the peer is currently online (best-effort, in-process).
    pub online: bool,
}

/// Response for a get-or-created conversation.
#[derive(Debug, Serialize)]
pub struct DmConversationResponse {
    /// Conversation ID.
    pub id: String,
    /// The other participant's user ID.
    pub peer_id: String,
    /// The other participant's display name (or email fallback).
    pub peer_name: String,
    /// The other participant's avatar URL, if any.
    pub peer_avatar_url: Option<String>,
    /// Creation timestamp.
    pub created_at: String,
}

/// Response for a direct message.
#[derive(Debug, Serialize)]
pub struct DmMessageResponse {
    /// Message ID.
    pub id: String,
    /// Conversation ID.
    pub conversation_id: String,
    /// Sender's user ID.
    pub sender_id: String,
    /// Sender's display name (or email fallback).
    pub sender_name: Option<String>,
    /// Sender's avatar URL, if any.
    pub sender_avatar_url: Option<String>,
    /// Message content.
    pub content: String,
    /// Attachment file name, when the message carries one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_name: Option<String>,
    /// Attachment MIME type, when the message carries one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_mime: Option<String>,
    /// Attachment size in bytes, when the message carries one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_size_bytes: Option<i64>,
    /// Creation timestamp.
    pub created_at: String,
    /// Last update timestamp.
    pub updated_at: String,
}

/// Response for a conversation's message list.
#[derive(Debug, Serialize)]
pub struct DmMessageListResponse {
    /// The conversation's messages in ascending timeline order.
    pub messages: Vec<DmMessageResponse>,
}

impl From<DmMessage> for DmMessageResponse {
    fn from(msg: DmMessage) -> Self {
        let attachment = msg.attachment();
        Self {
            id: msg.id.to_string(),
            conversation_id: msg.conversation_id.to_string(),
            sender_id: msg.sender_id.to_string(),
            sender_name: None,
            sender_avatar_url: None,
            content: msg.content,
            attachment_name: attachment.as_ref().map(|a| a.name.clone()),
            attachment_mime: attachment.as_ref().map(|a| a.mime.clone()),
            attachment_size_bytes: attachment.as_ref().map(|a| a.size_bytes),
            created_at: msg.created_at.to_rfc3339(),
            updated_at: msg.updated_at.to_rfc3339(),
        }
    }
}

impl DmMessageResponse {
    /// Builds a message response enriched with public sender metadata.
    fn with_author(msg: DmMessage, author: Option<&User>) -> Self {
        let mut resp = Self::from(msg);
        if let Some(user) = author {
            resp.sender_name = resolve_sender_name(&user.display_name, &user.email);
            resp.sender_avatar_url.clone_from(&user.avatar_url);
        }
        resp
    }
}

fn require_org(auth: &AuthExtractor) -> Result<Uuid> {
    auth.require_org()
        .map_err(|(_status, message)| Error::Validation {
            field: "organization_id".to_string(),
            message,
        })
}

/// Returns the participant of `conversation` that is not `user_id`.
fn other_participant(conversation: &DmConversation, user_id: Uuid) -> Uuid {
    if conversation.participant_a == user_id {
        conversation.participant_b
    } else {
        conversation.participant_a
    }
}

/// Looks up a member of `org_id`, hiding users from other organizations.
async fn find_member_user(
    state: &AppState,
    conn: &mut PgConnection,
    org_id: Uuid,
    user_id: Uuid,
) -> Result<Option<User>> {
    let user_repo = PgUserRepository::new((*state.db_pool).clone());
    let users = user_repo
        .find_member_users_in_tx(conn, org_id, &[user_id])
        .await?;
    Ok(users.into_iter().next())
}

async fn enrich_messages(
    state: &AppState,
    conn: &mut PgConnection,
    org_id: Uuid,
    messages: Vec<DmMessage>,
) -> Result<Vec<DmMessageResponse>> {
    if messages.is_empty() {
        return Ok(Vec::new());
    }
    let sender_ids: Vec<Uuid> = messages
        .iter()
        .map(|m| m.sender_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let user_repo = PgUserRepository::new((*state.db_pool).clone());
    let users = user_repo
        .find_member_users_in_tx(conn, org_id, &sender_ids)
        .await?;
    let by_id: HashMap<Uuid, User> = users.into_iter().map(|u| (u.id, u)).collect();
    Ok(messages
        .into_iter()
        .map(|m| {
            let sender_id = m.sender_id;
            DmMessageResponse::with_author(m, by_id.get(&sender_id))
        })
        .collect())
}

/// Reasserts the tenant GUC and commits, or rolls back on any handler error.
///
/// The handler's original error is preserved; a rollback failure is secondary.
async fn finish_tenant_tx<T>(mut tenant: TenantTx<'_>, outcome: Result<T>) -> Result<T> {
    match outcome {
        Ok(value) => {
            if let Err(err) = tenant.reassert().await {
                let _ = tenant.rollback().await;
                return Err(err);
            }
            tenant.commit().await?;
            Ok(value)
        }
        Err(err) => {
            let _ = tenant.rollback().await;
            Err(err)
        }
    }
}

/// `GET /api/v1/dms/unread-count` — Returns the session user's total unread
/// direct messages across all conversations in the organization.
async fn unread_count(
    State(state): State<AppState>,
    auth: AuthExtractor,
) -> Result<Json<DmUnreadCountResponse>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let total =
            PgDmRepository::total_unread_for_user_in_tx(tenant.executor(), org_id, user_id).await?;
        Ok(Json(DmUnreadCountResponse {
            unread_count: total,
        }))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `GET /api/v1/dms/{conversation_id}/presence` — Returns the other participant's
/// current online presence (best-effort, in-process snapshot).
async fn conversation_presence(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(conversation_id): Path<Uuid>,
) -> Result<Json<DmPresenceResponse>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let conversation = PgDmRepository::find_for_participant_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            user_id,
        )
        .await?
        .ok_or_else(|| Error::Forbidden("Not a conversation participant".to_string()))?;

        let peer_id = other_participant(&conversation, user_id);
        let online = state.presence.is_online(peer_id);
        Ok(Json(DmPresenceResponse {
            user_id: peer_id.to_string(),
            online,
        }))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// Creates the direct-message router.
pub fn create_dms_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_conversations))
        .route("/", post(create_conversation))
        .route("/unread-count", get(unread_count))
        .route("/{conversation_id}/presence", get(conversation_presence))
        .route("/{conversation_id}/messages", get(list_messages))
        .route("/{conversation_id}/messages", post(post_message))
        .route("/{conversation_id}/read", post(mark_read))
        .route(
            "/{conversation_id}/messages/{message_id}",
            patch(edit_message),
        )
        .route(
            "/{conversation_id}/messages/{message_id}",
            delete(delete_message),
        )
        .route(
            "/{conversation_id}/messages/{message_id}/attachment",
            // FileService::store_dm_attachment enforces FLORA_STORAGE__MAX_UPLOAD_BYTES
            // while streaming, so axum's 2 MiB default body cap must not reject first.
            post(upload_attachment).layer(DefaultBodyLimit::disable()),
        )
        .route(
            "/{conversation_id}/messages/{message_id}/attachment",
            get(download_attachment),
        )
}

/// `GET /api/v1/dms` — Lists the session user's direct-message conversations.
async fn list_conversations(
    State(state): State<AppState>,
    auth: AuthExtractor,
) -> Result<Json<DmConversationListResponse>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let summaries =
            PgDmRepository::list_for_user_in_tx(tenant.executor(), org_id, user_id).await?;
        let peer_ids: Vec<Uuid> = summaries
            .iter()
            .map(|s| s.peer_id)
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let users = user_repo
            .find_member_users_in_tx(tenant.executor(), org_id, &peer_ids)
            .await?;
        let by_id: HashMap<Uuid, User> = users.into_iter().map(|u| (u.id, u)).collect();

        Ok(Json(DmConversationListResponse {
            conversations: summaries
                .into_iter()
                .map(|summary| {
                    let author = by_id.get(&summary.peer_id);
                    summary_response(summary, author)
                })
                .collect(),
        }))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

fn summary_response(
    summary: DmConversationSummary,
    author: Option<&User>,
) -> DmConversationSummaryResponse {
    let (peer_name, peer_avatar_url) = match author {
        Some(user) => (
            resolve_sender_name(&user.display_name, &user.email).unwrap_or(summary.peer_name),
            user.avatar_url.clone(),
        ),
        None => (summary.peer_name, summary.peer_avatar_url),
    };
    DmConversationSummaryResponse {
        id: summary.id.to_string(),
        peer_id: summary.peer_id.to_string(),
        peer_name,
        peer_avatar_url,
        last_message_preview: summary.last_message_preview,
        last_message_at: summary.last_message_at.map(|at| at.to_rfc3339()),
        unread_count: summary.unread_count,
        updated_at: summary.updated_at.to_rfc3339(),
    }
}

/// `POST /api/v1/dms` — Gets or creates the conversation with `user_id`.
async fn create_conversation(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<CreateDmRequest>,
) -> Result<Json<DmConversationResponse>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let peer_id = req.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        if peer_id == user_id {
            return Err(Error::Validation {
                field: "user_id".to_string(),
                message: "cannot start a conversation with yourself".to_string(),
            });
        }
        ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, peer_id)
            .await
            .map_err(map_peer_validation)?;

        let (conversation, _inserted) =
            PgDmRepository::find_or_create_in_tx(tenant.executor(), org_id, user_id, peer_id)
                .await?;
        let peer = other_participant(&conversation, user_id);
        let author = find_member_user(&state, tenant.executor(), org_id, peer).await?;
        let peer_name = author
            .as_ref()
            .and_then(|user| resolve_sender_name(&user.display_name, &user.email))
            .unwrap_or_else(|| peer.to_string());
        let peer_avatar_url = author.and_then(|user| user.avatar_url);

        Ok(Json(DmConversationResponse {
            id: conversation.id.to_string(),
            peer_id: peer.to_string(),
            peer_name,
            peer_avatar_url,
            created_at: conversation.created_at.to_rfc3339(),
        }))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

fn map_peer_validation(err: Error) -> Error {
    match err {
        Error::Validation { .. } => Error::Validation {
            field: "user_id".to_string(),
            message: "user is not a member of this organization".to_string(),
        },
        other => other,
    }
}

/// `POST /api/v1/dms/{conversation_id}/read` — Marks the conversation as read
/// for the session user.
///
/// Looks the conversation up by `(organization_id, id)` first so a missing or
/// cross-tenant conversation is `404` before the participant check (`403`).
async fn mark_read(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(conversation_id): Path<Uuid>,
) -> Result<StatusCode> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let conversation =
            PgDmRepository::find_in_org_in_tx(tenant.executor(), org_id, conversation_id)
                .await?
                .ok_or_else(|| Error::MessageNotFound(conversation_id.to_string()))?;

        if conversation.participant_a != user_id && conversation.participant_b != user_id {
            return Err(Error::Forbidden(
                "Not a conversation participant".to_string(),
            ));
        }

        let marked =
            PgDmRepository::mark_read_in_tx(tenant.executor(), org_id, conversation_id, user_id)
                .await?;
        if !marked {
            return Err(Error::MessageNotFound(conversation_id.to_string()));
        }
        // Reading the conversation clears its unread DM notification. Best-effort:
        // a failure here must not undo the read mark.
        if let Err(e) = PgNotificationRepository::mark_target_as_read_in_tx(
            tenant.executor(),
            org_id,
            user_id,
            NotificationType::DirectMessage,
            conversation_id,
        )
        .await
        {
            tracing::warn!(%org_id, %conversation_id, error = %e, "DM notification read-mark failed (best-effort)");
        }
        Ok(())
    }
    .await;

    finish_tenant_tx(tenant, outcome).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/dms/{conversation_id}/messages` — Lists a conversation's messages.
async fn list_messages(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(conversation_id): Path<Uuid>,
    Query(params): Query<ListDmMessagesQuery>,
) -> Result<Json<DmMessageListResponse>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let after = params
        .after
        .as_deref()
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| Error::Validation {
            field: "after".to_string(),
            message: "invalid message cursor".to_string(),
        })?;
    let before = params
        .before
        .as_deref()
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| Error::Validation {
            field: "before".to_string(),
            message: "invalid message cursor".to_string(),
        })?;
    if after.is_some() && before.is_some() {
        return Err(Error::Validation {
            field: "before".to_string(),
            message: "before cannot be combined with after".to_string(),
        });
    }
    let limit = params.limit.unwrap_or(50).clamp(1, 100);
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let _conversation = PgDmRepository::find_for_participant_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            user_id,
        )
        .await?
        .ok_or_else(|| Error::Forbidden("Not a conversation participant".to_string()))?;

        // `after`+`before` together were rejected above, before this tx.
        let messages = if let Some(before) = before {
            PgDmRepository::list_messages_before_in_tx(
                tenant.executor(),
                org_id,
                conversation_id,
                before,
                limit,
            )
            .await?
        } else if let Some(after) = after {
            PgDmRepository::list_messages_after_in_tx(
                tenant.executor(),
                org_id,
                conversation_id,
                after,
                limit,
            )
            .await?
        } else {
            PgDmRepository::list_messages_in_tx(
                tenant.executor(),
                org_id,
                conversation_id,
                limit,
            )
            .await?
        };
        let messages = enrich_messages(&state, tenant.executor(), org_id, messages).await?;
        Ok(Json(DmMessageListResponse { messages }))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `POST /api/v1/dms/{conversation_id}/messages` — Sends a direct message.
async fn post_message(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(conversation_id): Path<Uuid>,
    Json(req): Json<CreateDmMessageRequest>,
) -> Result<(StatusCode, Json<DmMessageResponse>)> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let conversation = PgDmRepository::find_for_participant_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            user_id,
        )
        .await?
        .ok_or_else(|| Error::Forbidden("Not a conversation participant".to_string()))?;
        let peer_id = other_participant(&conversation, user_id);

        let content = req.content.trim();
        if content.is_empty() {
            return Err(Error::Validation {
                field: "content".to_string(),
                message: "message content cannot be empty".to_string(),
            });
        }
        if content.chars().count() > 10_000 {
            return Err(Error::Validation {
                field: "content".to_string(),
                message: "message content exceeds 10000 characters".to_string(),
            });
        }

        // 184: posting requires the declared message/channel write permission.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            DM_WRITE_PERMISSIONS,
        )
        .await?;

        let message = DmMessage::new(conversation_id, org_id, user_id, content);
        let created = PgDmRepository::create_message_in_tx(tenant.executor(), &message).await?;
        let author = find_member_user(&state, tenant.executor(), org_id, created.sender_id).await?;
        Ok((
            DmMessageResponse::with_author(created, author.as_ref()),
            peer_id,
        ))
    }
    .await;

    let (resp, peer_id) = finish_tenant_tx(tenant, outcome).await?;

    realtime::publish(
        &state.realtime_hub,
        HubEnvelope::for_conversation(
            org_id,
            conversation_id,
            RealtimeEvent::NewDirectMessage {
                conversation_id,
                message: DmMessageEventPayload {
                    id: resp.id.clone(),
                    conversation_id: resp.conversation_id.clone(),
                    sender_id: resp.sender_id.clone(),
                    sender_name: resp.sender_name.clone(),
                    sender_avatar_url: resp.sender_avatar_url.clone(),
                    content: resp.content.clone(),
                    attachment_name: resp.attachment_name.clone(),
                    attachment_mime: resp.attachment_mime.clone(),
                    attachment_size_bytes: resp.attachment_size_bytes,
                    created_at: resp.created_at.clone(),
                    updated_at: resp.updated_at.clone(),
                },
            },
        ),
    );

    // Best-effort in-app notification, in its own tenant transaction after the
    // message commit: a failure here must never fail the DM send.
    if let Err(e) = maybe_notify_dm_peer(&state, org_id, conversation_id, user_id, peer_id).await {
        tracing::warn!(%org_id, %conversation_id, error = %e, "DM notification failed (best-effort)");
    }

    Ok((StatusCode::CREATED, Json(resp)))
}

/// Creates the peer's in-app notification for a new direct message.
///
/// `target_id` is the conversation, so the partial unique index on unread
/// notifications keeps at most one unread entry per DM instead of one per
/// message. Runs in its own tenant transaction and is called best-effort.
async fn maybe_notify_dm_peer(
    state: &AppState,
    org_id: Uuid,
    conversation_id: Uuid,
    sender_id: Uuid,
    peer_id: Uuid,
) -> Result<()> {
    if peer_id == sender_id {
        return Ok(());
    }
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        let notification = Notification::new(
            org_id,
            peer_id,
            NotificationType::DirectMessage,
            conversation_id,
            Some("/dms".to_string()),
        );
        // Conflict-safe unread dedup; suppression is not an error.
        let _ = PgNotificationRepository::create_in_tx(tenant.executor(), &notification).await?;
        Ok(())
    }
    .await;
    finish_tenant_tx(tenant, outcome).await
}

/// `PATCH /api/v1/dms/{conversation_id}/messages/{message_id}` — Edits an
/// authored direct message.
async fn edit_message(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path((conversation_id, message_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateDmMessageRequest>,
) -> Result<Json<DmMessageResponse>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let _conversation = PgDmRepository::find_for_participant_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            user_id,
        )
        .await?
        .ok_or_else(|| Error::Forbidden("Not a conversation participant".to_string()))?;

        let message = PgDmRepository::find_message_by_id_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            message_id,
        )
        .await?
        .ok_or_else(|| Error::MessageNotFound(message_id.to_string()))?;

        if message.sender_id != user_id {
            return Err(Error::Forbidden("Not the message author".to_string()));
        }

        // 184: editing also requires the declared edit/write permission.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            DM_EDIT_PERMISSIONS,
        )
        .await?;

        let content = req.content.trim();
        if content.is_empty() {
            return Err(Error::Validation {
                field: "content".to_string(),
                message: "message content cannot be empty".to_string(),
            });
        }
        if content.chars().count() > 10_000 {
            return Err(Error::Validation {
                field: "content".to_string(),
                message: "message content exceeds 10000 characters".to_string(),
            });
        }

        let updated = PgDmRepository::update_message_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            message_id,
            content,
        )
        .await?;
        let author = find_member_user(&state, tenant.executor(), org_id, updated.sender_id).await?;
        Ok(DmMessageResponse::with_author(updated, author.as_ref()))
    }
    .await;

    let resp = finish_tenant_tx(tenant, outcome).await?;

    realtime::publish(
        &state.realtime_hub,
        HubEnvelope::for_conversation(
            org_id,
            conversation_id,
            RealtimeEvent::DirectMessageUpdated {
                conversation_id,
                message: DmMessageEventPayload {
                    id: resp.id.clone(),
                    conversation_id: resp.conversation_id.clone(),
                    sender_id: resp.sender_id.clone(),
                    sender_name: resp.sender_name.clone(),
                    sender_avatar_url: resp.sender_avatar_url.clone(),
                    content: resp.content.clone(),
                    attachment_name: resp.attachment_name.clone(),
                    attachment_mime: resp.attachment_mime.clone(),
                    attachment_size_bytes: resp.attachment_size_bytes,
                    created_at: resp.created_at.clone(),
                    updated_at: resp.updated_at.clone(),
                },
            },
        ),
    );
    Ok(Json(resp))
}

/// `DELETE /api/v1/dms/{conversation_id}/messages/{message_id}` — Deletes an
/// authored direct message.
async fn delete_message(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path((conversation_id, message_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let _conversation = PgDmRepository::find_for_participant_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            user_id,
        )
        .await?
        .ok_or_else(|| Error::Forbidden("Not a conversation participant".to_string()))?;

        let message = PgDmRepository::find_message_by_id_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            message_id,
        )
        .await?
        .ok_or_else(|| Error::MessageNotFound(message_id.to_string()))?;

        if message.sender_id != user_id {
            return Err(Error::Forbidden("Not the message author".to_string()));
        }

        // 184: deleting also requires the declared delete permission (or
        // admin). The peer (non-author) keeps the authorship 403 above —
        // no moderation bypass in 1:1 conversations.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            DM_DELETE_PERMISSIONS,
        )
        .await?;

        PgDmRepository::delete_message_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            message_id,
        )
        .await?;
        Ok(message)
    }
    .await;

    let message = finish_tenant_tx(tenant, outcome).await?;

    // Best-effort: the message row is already gone; a storage failure must not
    // turn the primary delete into an error.
    if let Some(path) = message.attachment_path.as_deref() {
        state.file_service.discard_dm_attachment(path).await;
    }

    realtime::publish(
        &state.realtime_hub,
        HubEnvelope::for_conversation(
            org_id,
            conversation_id,
            RealtimeEvent::DirectMessageDeleted {
                conversation_id,
                message: DmMessageEventPayload {
                    id: message.id.to_string(),
                    conversation_id: message.conversation_id.to_string(),
                    sender_id: message.sender_id.to_string(),
                    sender_name: None,
                    sender_avatar_url: None,
                    content: message.content,
                    attachment_name: message.attachment_name.clone(),
                    attachment_mime: message.attachment_mime.clone(),
                    attachment_size_bytes: message.attachment_size_bytes,
                    created_at: message.created_at.to_rfc3339(),
                    updated_at: message.updated_at.to_rfc3339(),
                },
            },
        ),
    );
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/dms/{conversation_id}/messages/{message_id}/attachment` —
/// Attaches (or replaces) the single file of an authored direct message.
#[expect(
    clippy::too_many_lines,
    reason = "multipart parsing, staged-byte cleanup and the tenant write share one error path"
)]
async fn upload_attachment(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path((conversation_id, message_id)): Path<(Uuid, Uuid)>,
    mut multipart: Multipart,
) -> Result<Json<DmMessageResponse>> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let mut cleanup_path: Option<String> = None;

    let outcome = async {
        let _conversation = PgDmRepository::find_for_participant_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            user_id,
        )
        .await?
        .ok_or_else(|| Error::Forbidden("Not a conversation participant".to_string()))?;

        let message = PgDmRepository::find_message_by_id_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            message_id,
        )
        .await?
        .ok_or_else(|| Error::MessageNotFound(message_id.to_string()))?;
        if message.sender_id != user_id {
            return Err(Error::Forbidden("Not the message author".to_string()));
        }

        // 184: attaching requires the declared file-write permission,
        // checked before any bytes are staged.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            DM_ATTACH_PERMISSIONS,
        )
        .await?;

        let mut stored = None;
        while let Some(field) = multipart
            .next_field()
            .await
            .map_err(|e| Error::Validation {
                field: "multipart".to_string(),
                message: format!("invalid multipart payload: {e}"),
            })?
        {
            if field.name() != Some("file") {
                continue;
            }
            if stored.is_some() {
                return Err(Error::Validation {
                    field: "file".to_string(),
                    message: "only one attachment is supported per message".to_string(),
                });
            }
            let name = field
                .file_name()
                .map_or_else(|| "file".to_string(), ToString::to_string);
            let mime = field.content_type().map_or_else(
                || "application/octet-stream".to_string(),
                ToString::to_string,
            );
            let reader = StreamReader::new(TryStreamExt::map_err(field, |e| {
                std::io::Error::other(e.to_string())
            }));
            let attachment = state
                .file_service
                .store_dm_attachment(org_id, conversation_id, message_id, &name, &mime, reader)
                .await?;
            cleanup_path = Some(attachment.storage_path.clone());
            stored = Some(attachment);
        }

        let attachment = stored.ok_or_else(|| Error::Validation {
            field: "file".to_string(),
            message: "file field is required".to_string(),
        })?;
        let updated = PgDmRepository::set_attachment_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            message_id,
            &attachment,
        )
        .await?;
        let author = find_member_user(&state, tenant.executor(), org_id, updated.sender_id).await?;
        Ok((
            DmMessageResponse::with_author(updated, author.as_ref()),
            message.attachment_path,
        ))
    }
    .await;

    match finish_tenant_tx(tenant, outcome).await {
        Ok((resp, previous_path)) => {
            if let Some(path) = previous_path {
                state.file_service.discard_dm_attachment(&path).await;
            }
            realtime::publish(
                &state.realtime_hub,
                HubEnvelope::for_conversation(
                    org_id,
                    conversation_id,
                    RealtimeEvent::DirectMessageUpdated {
                        conversation_id,
                        message: DmMessageEventPayload {
                            id: resp.id.clone(),
                            conversation_id: resp.conversation_id.clone(),
                            sender_id: resp.sender_id.clone(),
                            sender_name: resp.sender_name.clone(),
                            sender_avatar_url: resp.sender_avatar_url.clone(),
                            content: resp.content.clone(),
                            attachment_name: resp.attachment_name.clone(),
                            attachment_mime: resp.attachment_mime.clone(),
                            attachment_size_bytes: resp.attachment_size_bytes,
                            created_at: resp.created_at.clone(),
                            updated_at: resp.updated_at.clone(),
                        },
                    },
                ),
            );
            Ok(Json(resp))
        }
        Err(err) => {
            if let Some(path) = cleanup_path {
                state.file_service.discard_dm_attachment(&path).await;
            }
            Err(err)
        }
    }
}

/// `GET /api/v1/dms/{conversation_id}/messages/{message_id}/attachment` —
/// Downloads a direct-message attachment as one of the two participants.
async fn download_attachment(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path((conversation_id, message_id)): Path<(Uuid, Uuid)>,
) -> Result<Response> {
    let org_id = require_org(&auth)?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let _conversation = PgDmRepository::find_for_participant_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            user_id,
        )
        .await?
        .ok_or_else(|| Error::Forbidden("Not a conversation participant".to_string()))?;

        let message = PgDmRepository::find_message_by_id_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            message_id,
        )
        .await?
        .ok_or_else(|| Error::MessageNotFound(message_id.to_string()))?;
        let attachment = message
            .attachment()
            .ok_or_else(|| Error::FileNotFound(message_id.to_string()))?;
        let file = state
            .file_service
            .open_dm_attachment(&attachment.storage_path)
            .await?;
        Ok((attachment, file))
    }
    .await;

    let (attachment, file) = finish_tenant_tx(tenant, outcome).await?;

    let disposition = format!(
        "attachment; filename=\"{}\"",
        attachment.name.replace('"', "_")
    );
    let mut response = Response::new(Body::from_stream(ReaderStream::new(file)));
    let headers = response.headers_mut();
    let _ = headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&attachment.mime)
            .unwrap_or(HeaderValue::from_static("application/octet-stream")),
    );
    let _ = headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition).unwrap_or(HeaderValue::from_static("attachment")),
    );
    let _ = headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    let _ = headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}
