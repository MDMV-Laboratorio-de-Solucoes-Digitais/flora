//! Channel and message routes for real-time messaging.
//!
//! Per T035, T036.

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
use flora_core::models::{Channel, Message, Notification, NotificationType, User};
use flora_core::repositories::{
    PgChannelRepository, PgMembershipRepository, PgMessageRepository, PgNotificationRepository,
    PgUserRepository, PgWorkspaceRepository,
};
use flora_core::rls::{TenantTx, begin_tenant};
use sqlx::PgConnection;

use crate::AppState;
use crate::extractors::AuthExtractor;
use crate::realtime::{self, HubEnvelope, MessageEventPayload, RealtimeEvent, resolve_sender_name};
use crate::tenant::ensure_any_permission_in_tx;

// 186: permission lists live in flora_core::models::role::policy (single
// source); local names below keep call sites readable.
use flora_core::models::role::policy::{
    CHANNEL_DELETE as CHANNEL_DELETE_PERMISSIONS, CHANNEL_WRITE as CHANNEL_WRITE_PERMISSIONS,
    MESSAGE_DELETE as MESSAGE_DELETE_PERMISSIONS, MESSAGE_EDIT as MESSAGE_EDIT_PERMISSIONS,
    MESSAGE_WRITE as MESSAGE_WRITE_PERMISSIONS,
};

/// Request body for renaming a channel (185).
#[derive(Debug, Deserialize)]
pub struct RenameChannelRequest {
    /// The new channel name (trimmed; 1..=255 chars).
    pub name: String,
}

/// Query params for listing channels in a workspace.
#[derive(Debug, Deserialize)]
pub struct ListChannelsQuery {
    /// Workspace to list channels for.
    pub workspace_id: Uuid,
    /// When true, lists soft-deleted channels instead (189). Requires the
    /// restore permission (`channel:write` or admin); defaults to live channels.
    pub deleted: Option<bool>,
}

/// Query params for listing messages.
#[derive(Debug, Deserialize)]
pub struct ListMessagesQuery {
    /// Maximum number of messages to return.
    pub limit: Option<i64>,
    /// Return messages after this ID (cursor catch-up, ascending).
    pub after: Option<Uuid>,
    /// Accepted for compatibility (currently not used for keyset paging).
    pub before: Option<Uuid>,
}

/// Request body for creating a channel.
#[derive(Debug, Deserialize)]
pub struct CreateChannelRequest {
    /// The workspace ID where the channel will be created.
    pub workspace_id: Uuid,
    /// The name of the channel.
    pub name: String,
    /// The type of channel ("public" or "private").
    #[serde(rename = "type")]
    pub channel_type: Option<String>,
}

/// Request body for creating a message.
#[derive(Debug, Deserialize)]
pub struct CreateMessageRequest {
    /// The message content.
    pub content: String,
    /// Optional thread ID for replies.
    pub thread_id: Option<Uuid>,
}

/// Request body for editing a message.
#[derive(Debug, Deserialize)]
pub struct EditMessageRequest {
    /// The new message content.
    pub content: String,
}

/// Response for a channel.
#[derive(Debug, Serialize)]
pub struct ChannelResponse {
    /// The channel ID.
    pub id: String,
    /// The workspace ID.
    pub workspace_id: String,
    /// The channel name.
    pub name: String,
    /// The channel type.
    #[serde(rename = "type")]
    pub channel_type: String,
    /// The creation timestamp.
    pub created_at: String,
    /// Soft-deletion timestamp (189); null for live channels.
    pub deleted_at: Option<String>,
}

/// Response for a message.
#[derive(Debug, Serialize, Clone)]
pub struct MessageResponse {
    /// The message ID.
    pub id: String,
    /// The channel ID.
    pub channel_id: String,
    /// The sender's user ID.
    pub sender_id: String,
    /// The sender's public display name (or email fallback).
    pub sender_name: Option<String>,
    /// The sender's avatar URL, if any.
    pub sender_avatar_url: Option<String>,
    /// The message content.
    pub content: String,
    /// The thread ID if this is a reply.
    pub thread_id: Option<String>,
    /// Whether the message has been edited.
    pub is_edited: bool,
    /// The creation timestamp.
    pub created_at: String,
    /// The last update timestamp.
    pub updated_at: String,
}

impl From<Message> for MessageResponse {
    fn from(msg: Message) -> Self {
        Self {
            id: msg.id.to_string(),
            channel_id: msg.channel_id.to_string(),
            sender_id: msg.sender_id.to_string(),
            sender_name: None,
            sender_avatar_url: None,
            content: msg.content,
            thread_id: msg.thread_id.map(|id| id.to_string()),
            is_edited: msg.is_edited,
            created_at: msg.created_at.to_rfc3339(),
            updated_at: msg.updated_at.to_rfc3339(),
        }
    }
}

impl MessageResponse {
    /// Builds a message response enriched with public author metadata.
    fn with_author(msg: Message, author: Option<&User>) -> Self {
        let mut resp = Self::from(msg);
        if let Some(user) = author {
            resp.sender_name = resolve_sender_name(&user.display_name, &user.email);
            resp.sender_avatar_url.clone_from(&user.avatar_url);
        }
        resp
    }
}

async fn enrich_messages(
    state: &AppState,
    executor: &mut PgConnection,
    org_id: Uuid,
    msgs: Vec<Message>,
) -> Result<Vec<MessageResponse>> {
    let active: Vec<Message> = msgs.into_iter().filter(|m| !m.is_deleted).collect();
    if active.is_empty() {
        return Ok(Vec::new());
    }
    let sender_ids: Vec<Uuid> = active
        .iter()
        .map(|m| m.sender_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let user_repo = PgUserRepository::new((*state.db_pool).clone());
    let users = user_repo
        .find_member_users_in_tx(executor, org_id, &sender_ids)
        .await?;
    let by_id: HashMap<Uuid, User> = users.into_iter().map(|u| (u.id, u)).collect();
    Ok(active
        .into_iter()
        .map(|m| {
            let author = by_id.get(&m.sender_id);
            MessageResponse::with_author(m, author)
        })
        .collect())
}

async fn enrich_single_message(
    state: &AppState,
    executor: &mut PgConnection,
    org_id: Uuid,
    msg: Message,
) -> Result<MessageResponse> {
    let user_repo = PgUserRepository::new((*state.db_pool).clone());
    let users = user_repo
        .find_member_users_in_tx(executor, org_id, &[msg.sender_id])
        .await?;
    let author = users.into_iter().next();
    Ok(MessageResponse::with_author(msg, author.as_ref()))
}

impl From<&MessageResponse> for MessageEventPayload {
    fn from(msg: &MessageResponse) -> Self {
        Self {
            id: msg.id.clone(),
            channel_id: msg.channel_id.clone(),
            sender_id: msg.sender_id.clone(),
            sender_name: msg.sender_name.clone(),
            sender_avatar_url: msg.sender_avatar_url.clone(),
            content: msg.content.clone(),
            thread_id: msg.thread_id.clone(),
            is_edited: msg.is_edited,
            created_at: msg.created_at.clone(),
            updated_at: msg.updated_at.clone(),
        }
    }
}

impl From<Channel> for ChannelResponse {
    fn from(ch: Channel) -> Self {
        Self {
            id: ch.id.to_string(),
            workspace_id: ch.workspace_id.to_string(),
            name: ch.name,
            channel_type: ch.channel_type.to_string(),
            created_at: ch.created_at.to_rfc3339(),
            deleted_at: ch.deleted_at.map(|deleted_at| deleted_at.to_rfc3339()),
        }
    }
}

fn emit_event(state: &AppState, org_id: Uuid, channel_id: Uuid, event: RealtimeEvent) {
    realtime::publish(
        &state.realtime_hub,
        HubEnvelope::new(org_id, channel_id, event),
    );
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

/// Creates the channels router.
pub fn create_channels_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_channels))
        .route("/", post(create_channel))
        .route("/{channel_id}", patch(rename_channel))
        .route("/{channel_id}", delete(delete_channel))
        .route("/{channel_id}/restore", post(restore_channel))
        .route("/{channel_id}/messages", get(list_messages))
        .route("/{channel_id}/messages", post(post_message))
        .route("/{channel_id}/messages/{msg_id}", patch(edit_message))
        .route("/{channel_id}/messages/{msg_id}", delete(delete_message))
}

/// `GET /api/v1/channels?workspace_id=...` — List channels in a workspace.
async fn list_channels(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Query(params): Query<ListChannelsQuery>,
) -> Result<Json<Vec<ChannelResponse>>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;
    let workspace_id = params.workspace_id;

    let outcome = async {
        let _ = membership_repo
            .find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;

        let workspace = workspace_repo
            .find_by_id_in_tx(tenant.executor(), workspace_id)
            .await?
            .ok_or_else(|| Error::Validation {
                field: "workspace_id".to_string(),
                message: "workspace not found".to_string(),
            })?;
        if workspace.organization_id != org_id {
            return Err(Error::Forbidden(
                "Workspace belongs to a different organization".to_string(),
            ));
        }

        // 189: deleted listing is gated by the restore permission — viewers
        // and non-members never see names of soft-deleted channels.
        if params.deleted == Some(true) {
            ensure_any_permission_in_tx(
                &state,
                tenant.executor(),
                org_id,
                user_id,
                CHANNEL_WRITE_PERMISSIONS,
            )
            .await?;
            let deleted = PgChannelRepository::list_deleted_by_workspace_in_tx(
                tenant.executor(),
                org_id,
                workspace_id,
            )
            .await?;
            return Ok(Json(
                deleted.into_iter().map(ChannelResponse::from).collect(),
            ));
        }

        let listed =
            PgChannelRepository::find_by_workspace_id_in_tx(tenant.executor(), workspace_id)
                .await?;
        Ok(Json(
            listed.into_iter().map(ChannelResponse::from).collect(),
        ))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `POST /api/v1/channels` — Create a channel in a workspace.
async fn create_channel(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<CreateChannelRequest>,
) -> Result<(StatusCode, Json<ChannelResponse>)> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;
    let workspace_id = req.workspace_id;
    let channel_type =
        req.channel_type
            .as_deref()
            .map_or(flora_core::models::ChannelType::Public, |s| match s {
                "Private" | "private" => flora_core::models::ChannelType::Private,
                _ => flora_core::models::ChannelType::Public,
            });

    let outcome = async {
        let _ = membership_repo
            .find_by_user_and_organization_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;

        let workspace = workspace_repo
            .find_by_id_in_tx(tenant.executor(), workspace_id)
            .await?
            .ok_or_else(|| Error::Validation {
                field: "workspace_id".to_string(),
                message: "workspace not found".to_string(),
            })?;
        if workspace.organization_id != org_id {
            return Err(Error::Forbidden(
                "Workspace belongs to a different organization".to_string(),
            ));
        }

        // 181: creating a channel requires the declared write permission.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            CHANNEL_WRITE_PERMISSIONS,
        )
        .await?;

        let channel = Channel {
            id: Uuid::now_v7(),
            workspace_id,
            organization_id: org_id,
            name: req.name,
            channel_type,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            is_deleted: false,
            deleted_at: None,
        };

        let created = PgChannelRepository::create_in_tx(tenant.executor(), &channel).await?;
        Ok(created)
    }
    .await;

    let created = finish_tenant_tx(tenant, outcome).await?;
    tracing::info!(channel_id = %created.id, workspace_id = %workspace_id, user_id = %user_id, "Channel created");
    Ok((StatusCode::CREATED, Json(ChannelResponse::from(created))))
}

/// `PATCH /api/v1/channels/{channel_id}` — Renames a channel (185).
///
/// Requires `channel:write` (or admin). Cross-org channels return the
/// same `ChannelNotAccessible` as message reads (no existence oracle
/// beyond the existing convention).
async fn rename_channel(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(channel_id): Path<Uuid>,
    Json(req): Json<RenameChannelRequest>,
) -> Result<Json<ChannelResponse>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let user_id = auth.user_id;
    let name = req.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 255 {
        return Err(Error::Validation {
            field: "name".to_string(),
            message: "channel name must be 1..=255 characters".to_string(),
        });
    }
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let channel = PgChannelRepository::find_by_id_in_tx(tenant.executor(), channel_id)
            .await?
            .ok_or_else(|| Error::ChannelNotFound(channel_id.to_string()))?;
        if channel.organization_id != org_id {
            return Err(Error::ChannelNotAccessible(channel_id.to_string()));
        }
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            CHANNEL_WRITE_PERMISSIONS,
        )
        .await?;
        let updated =
            PgChannelRepository::update_name_in_tx(tenant.executor(), org_id, channel_id, &name)
                .await?
                .ok_or_else(|| Error::ChannelNotFound(channel_id.to_string()))?;
        Ok(Json(ChannelResponse::from(updated)))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `DELETE /api/v1/channels/{channel_id}` — Deletes a channel (185).
///
/// Requires `channel:delete` (or admin). Soft-delete since 187: the row
/// and its messages survive marked; restore brings them back.
/// Cross-org channels return `ChannelNotAccessible`, like reads.
async fn delete_channel(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(channel_id): Path<Uuid>,
) -> Result<StatusCode> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let channel = PgChannelRepository::find_by_id_in_tx(tenant.executor(), channel_id)
            .await?
            .ok_or_else(|| Error::ChannelNotFound(channel_id.to_string()))?;
        if channel.organization_id != org_id {
            return Err(Error::ChannelNotAccessible(channel_id.to_string()));
        }
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            CHANNEL_DELETE_PERMISSIONS,
        )
        .await?;
        let deleted =
            PgChannelRepository::delete_in_tx(tenant.executor(), org_id, channel_id).await?;
        if !deleted {
            return Err(Error::ChannelNotFound(channel_id.to_string()));
        }
        Ok(())
    }
    .await;

    let () = finish_tenant_tx(tenant, outcome).await?;
    tracing::info!(channel_id = %channel_id, user_id = %user_id, "Channel deleted");
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/channels/{channel_id}/restore` — Restores a soft-deleted
/// channel (187).
///
/// Requires `channel:write` (or admin) — restoring is a write, not a
/// delete. A channel that is not deleted (or missing/cross-org) is 404;
/// membership is re-checked by the guard for every attempt.
async fn restore_channel(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(channel_id): Path<Uuid>,
) -> Result<Json<ChannelResponse>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        // Membership+permission first (403 for non-members/viewers), then
        // the deleted-only lookup decides 404 vs restore.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            CHANNEL_WRITE_PERMISSIONS,
        )
        .await?;
        let _deleted =
            PgChannelRepository::find_deleted_in_tx(tenant.executor(), org_id, channel_id)
                .await?
                .ok_or_else(|| Error::ChannelNotFound(channel_id.to_string()))?;
        let restored = PgChannelRepository::restore_in_tx(tenant.executor(), org_id, channel_id)
            .await?
            .ok_or_else(|| Error::ChannelNotFound(channel_id.to_string()))?;
        Ok(Json(ChannelResponse::from(restored)))
    }
    .await;

    let response = finish_tenant_tx(tenant, outcome).await?;
    tracing::info!(channel_id = %channel_id, user_id = %user_id, "Channel restored");
    Ok(response)
}

/// `GET /api/v1/channels/{channel_id}/messages` — List messages in a channel.
///
/// - With `after=<message_id>`: returns catch-up messages after cursor in ascending timeline order.
/// - Without `after`: returns recent messages (current behavior, newest-first).
async fn list_messages(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(channel_id): Path<Uuid>,
    Query(params): Query<ListMessagesQuery>,
) -> Result<Json<Vec<MessageResponse>>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let limit = usize::try_from(params.limit.unwrap_or(50).clamp(1, 100)).unwrap_or(50);
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let channel = PgChannelRepository::find_by_id_in_tx(tenant.executor(), channel_id)
            .await?
            .ok_or_else(|| Error::ChannelNotFound(channel_id.to_string()))?;

        if channel.organization_id != org_id {
            return Err(Error::ChannelNotAccessible(channel_id.to_string()));
        }

        if let Some(after_id) = params.after {
            let msgs = PgMessageRepository::find_by_channel_id_after_in_tx(
                tenant.executor(),
                channel_id,
                after_id,
                limit,
            )
            .await?;
            return enrich_messages(&state, tenant.executor(), org_id, msgs).await;
        }

        let page = PgMessageRepository::find_by_channel_id_in_tx(
            tenant.executor(),
            channel_id,
            flora_core::models::Pagination { limit, offset: 0 },
        )
        .await?;

        enrich_messages(&state, tenant.executor(), org_id, page.items).await
    }
    .await;

    let resp = finish_tenant_tx(tenant, outcome).await?;
    Ok(Json(resp))
}

/// `POST /api/v1/channels/{channel_id}/messages` — Post a message.
async fn post_message(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(channel_id): Path<Uuid>,
    Json(req): Json<CreateMessageRequest>,
) -> Result<(StatusCode, Json<MessageResponse>)> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        let channel = PgChannelRepository::find_by_id_in_tx(tenant.executor(), channel_id)
            .await?
            .ok_or_else(|| Error::ChannelNotFound(channel_id.to_string()))?;

        if channel.organization_id != org_id {
            return Err(Error::ChannelNotAccessible(channel_id.to_string()));
        }

        if req.content.trim().is_empty() {
            return Err(Error::Validation {
                field: "content".to_string(),
                message: "message content cannot be empty".to_string(),
            });
        }

        if let Some(parent_id) = req.thread_id {
            validate_thread_parent_in_tx(tenant.executor(), org_id, channel_id, parent_id).await?;
        }

        // 181: posting requires the declared message/channel write permission.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            MESSAGE_WRITE_PERMISSIONS,
        )
        .await?;

        let mut message = Message::new(channel_id, org_id, user_id, &req.content);
        message.thread_id = req.thread_id;
        let created = PgMessageRepository::create_in_tx(tenant.executor(), &message).await?;
        let resp =
            enrich_single_message(&state, tenant.executor(), org_id, created.clone()).await?;
        Ok((created, resp))
    }
    .await;

    let (created, resp) = finish_tenant_tx(tenant, outcome).await?;

    // 019: best-effort reply notification (must not fail the message path).
    // It runs in its own tenant transaction after the message commit.
    if let Some(parent_id) = created.thread_id
        && let Err(e) = maybe_notify_reply(
            &state,
            org_id,
            channel_id,
            parent_id,
            created.sender_id,
            created.id,
        )
        .await
    {
        tracing::warn!(
            error = %e,
            message_id = %created.id,
            parent_id = %parent_id,
            "Failed to create reply notification"
        );
    }

    emit_event(
        &state,
        org_id,
        channel_id,
        RealtimeEvent::NewMessage {
            channel_id,
            message: MessageEventPayload::from(&resp),
        },
    );

    tracing::debug!(message_id = %resp.id, channel_id = %channel_id, user_id = %user_id, "Message posted");
    Ok((StatusCode::CREATED, Json(resp)))
}

async fn maybe_notify_reply(
    state: &AppState,
    org_id: Uuid,
    channel_id: Uuid,
    parent_id: Uuid,
    sender_id: Uuid,
    reply_id: Uuid,
) -> Result<()> {
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        let parent = PgMessageRepository::find_by_id_in_tx(tenant.executor(), parent_id).await?;
        let Some(parent) = parent else {
            return Ok(());
        };

        if parent.is_deleted
            || parent.organization_id != org_id
            || parent.channel_id != channel_id
            || parent.sender_id == sender_id
        {
            return Ok(());
        }

        let notification = Notification::new(
            org_id,
            parent.sender_id,
            NotificationType::Reply,
            reply_id,
            None,
        );
        // 022: conflict-safe unread dedup; suppression is not an error.
        let _ = PgNotificationRepository::create_in_tx(tenant.executor(), &notification).await?;
        Ok(())
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// Validates a thread parent for any message-write path (HTTP and WebSocket).
///
/// 145: the FK `messages.thread_id` is global, so without this check a client could
/// persist cross-tenant references (using 201/MessageSent as an existence oracle),
/// reply across channels, reply to a deleted message, or nest a reply under a reply
/// (which the UI would surface as an orphan). The same `422`/field/message is used
/// for every failure so the error never discloses whether the UUID exists.
///
/// # Errors
///
/// Returns `Error::Validation` when the parent is missing, belongs to another
/// organization or channel, is soft-deleted, or is itself a reply.
pub(crate) async fn validate_thread_parent_in_tx(
    executor: &mut PgConnection,
    org_id: Uuid,
    channel_id: Uuid,
    thread_id: Uuid,
) -> Result<()> {
    let parent = PgMessageRepository::find_by_id_in_tx(executor, thread_id)
        .await?
        .ok_or_else(|| Error::Validation {
            field: "thread_id".to_string(),
            message: "parent message not available".to_string(),
        })?;
    if parent.organization_id != org_id
        || parent.channel_id != channel_id
        || parent.thread_id.is_some()
        || parent.is_deleted
    {
        return Err(Error::Validation {
            field: "thread_id".to_string(),
            message: "parent message not available".to_string(),
        });
    }
    Ok(())
}

/// `PATCH /api/v1/channels/{channel_id}/messages/{msg_id}` — Edit a message.
async fn edit_message(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path((channel_id, msg_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<EditMessageRequest>,
) -> Result<Json<MessageResponse>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        let channel = PgChannelRepository::find_by_id_in_tx(tenant.executor(), channel_id)
            .await?
            .ok_or_else(|| Error::ChannelNotFound(channel_id.to_string()))?;
        if channel.organization_id != org_id {
            return Err(Error::ChannelNotAccessible(channel_id.to_string()));
        }

        let existing = PgMessageRepository::find_by_id_in_tx(tenant.executor(), msg_id)
            .await?
            .ok_or_else(|| Error::MessageNotFound(msg_id.to_string()))?;

        if existing.channel_id != channel_id || existing.organization_id != org_id {
            return Err(Error::MessageNotFound(msg_id.to_string()));
        }
        if existing.sender_id != user_id {
            return Err(Error::Forbidden("Not the message author".to_string()));
        }
        // 181: editing also requires the declared edit/write permission.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            MESSAGE_EDIT_PERMISSIONS,
        )
        .await?;
        if req.content.trim().is_empty() {
            return Err(Error::Validation {
                field: "content".to_string(),
                message: "message content cannot be empty".to_string(),
            });
        }

        let mut updated = existing.clone();
        updated.content = req.content;
        let saved = PgMessageRepository::update_in_tx(tenant.executor(), msg_id, &updated).await?;
        enrich_single_message(&state, tenant.executor(), org_id, saved).await
    }
    .await;

    let resp = finish_tenant_tx(tenant, outcome).await?;

    emit_event(
        &state,
        org_id,
        channel_id,
        RealtimeEvent::MessageUpdated {
            channel_id,
            message: MessageEventPayload::from(&resp),
        },
    );

    Ok(Json(resp))
}

/// `DELETE /api/v1/channels/{channel_id}/messages/{msg_id}` — Delete a message.
async fn delete_message(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path((channel_id, msg_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        let channel = PgChannelRepository::find_by_id_in_tx(tenant.executor(), channel_id)
            .await?
            .ok_or_else(|| Error::ChannelNotFound(channel_id.to_string()))?;
        if channel.organization_id != org_id {
            return Err(Error::ChannelNotAccessible(channel_id.to_string()));
        }

        let existing = PgMessageRepository::find_by_id_in_tx(tenant.executor(), msg_id)
            .await?
            .ok_or_else(|| Error::MessageNotFound(msg_id.to_string()))?;

        if existing.channel_id != channel_id || existing.organization_id != org_id {
            return Err(Error::MessageNotFound(msg_id.to_string()));
        }
        // 181: authors need delete permission (or admin); admins moderate
        // other users' messages. Non-author without the list stays 403 with
        // the pre-existing authorship message (no permission oracle); only a
        // Forbidden guard denial is remapped — real DB errors propagate.
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            MESSAGE_DELETE_PERMISSIONS,
        )
        .await
        .map_err(|err| {
            if existing.sender_id == user_id || !matches!(err, Error::Forbidden(_)) {
                err
            } else {
                Error::Forbidden("Not the message author".to_string())
            }
        })?;

        PgMessageRepository::soft_delete_in_tx(tenant.executor(), msg_id).await?;
        let deleted = PgMessageRepository::find_by_id_in_tx(tenant.executor(), msg_id)
            .await?
            .unwrap_or(existing);
        enrich_single_message(&state, tenant.executor(), org_id, deleted).await
    }
    .await;

    let resp = finish_tenant_tx(tenant, outcome).await?;

    emit_event(
        &state,
        org_id,
        channel_id,
        RealtimeEvent::MessageDeleted {
            channel_id,
            message: MessageEventPayload::from(&resp),
        },
    );

    Ok(StatusCode::NO_CONTENT)
}
