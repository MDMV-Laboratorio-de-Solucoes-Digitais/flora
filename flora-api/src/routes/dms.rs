//! Direct-message routes for 1:1 conversations.
//!
//! Conversations are scoped to the session organization and restricted to their
//! two participants. Handlers run inside a tenant transaction and reuse the same
//! `422`/`403` conventions as the channel routes.

use std::collections::{HashMap, HashSet};

use axum::{
    Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, patch, post},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use flora_core::error::{Error, Result};
use flora_core::models::{DmConversation, DmConversationSummary, DmMessage, User};
use flora_core::repositories::{PgDmRepository, PgUserRepository};
use flora_core::rls::{TenantTx, begin_tenant};
use sqlx::PgConnection;

use crate::AppState;
use crate::extractors::AuthExtractor;
use crate::realtime::{
    self, DmMessageEventPayload, HubEnvelope, RealtimeEvent, resolve_sender_name,
};
use crate::tenant::ensure_user_in_org_in_tx;

/// Query params for listing direct messages.
#[derive(Debug, Deserialize)]
pub struct ListDmMessagesQuery {
    /// Maximum number of messages to return (default 50, clamped to 1..=100).
    pub limit: Option<i64>,
    /// When set, only messages with an id greater than this UUID are returned.
    pub after: Option<String>,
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
        Self {
            id: msg.id.to_string(),
            conversation_id: msg.conversation_id.to_string(),
            sender_id: msg.sender_id.to_string(),
            sender_name: None,
            sender_avatar_url: None,
            content: msg.content,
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

        let messages = match after {
            Some(after) => {
                PgDmRepository::list_messages_after_in_tx(
                    tenant.executor(),
                    org_id,
                    conversation_id,
                    after,
                    limit,
                )
                .await?
            }
            None => {
                PgDmRepository::list_messages_in_tx(
                    tenant.executor(),
                    org_id,
                    conversation_id,
                    limit,
                )
                .await?
            }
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
        let _conversation = PgDmRepository::find_for_participant_in_tx(
            tenant.executor(),
            org_id,
            conversation_id,
            user_id,
        )
        .await?
        .ok_or_else(|| Error::Forbidden("Not a conversation participant".to_string()))?;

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

        let message = DmMessage::new(conversation_id, org_id, user_id, content);
        let created = PgDmRepository::create_message_in_tx(tenant.executor(), &message).await?;
        let author = find_member_user(&state, tenant.executor(), org_id, created.sender_id).await?;
        Ok(DmMessageResponse::with_author(created, author.as_ref()))
    }
    .await;

    let resp = finish_tenant_tx(tenant, outcome).await?;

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
                    created_at: resp.created_at.clone(),
                    updated_at: resp.updated_at.clone(),
                },
            },
        ),
    );

    Ok((StatusCode::CREATED, Json(resp)))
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
                    created_at: message.created_at.to_rfc3339(),
                    updated_at: message.updated_at.to_rfc3339(),
                },
            },
        ),
    );
    Ok(StatusCode::NO_CONTENT)
}
