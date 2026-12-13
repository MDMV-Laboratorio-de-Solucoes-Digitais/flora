//! WebSocket module for real-time messaging with organization-scoped connections.
//!
//! Per T034.1 & FR-035: Validates `organization_id` on connection and message publishing,
//! enforcing multi-tenancy isolation for all WebSocket operations.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use axum::{
    extract::{
        Query, State,
        ws::{
            CloseFrame, Utf8Bytes, WebSocket, WebSocketUpgrade,
            rejection::WebSocketUpgradeRejection,
        },
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use flora_core::error::Error as CoreError;
use flora_core::models::{Message, Permission};
use flora_core::repositories::{
    PgChannelRepository, PgDmRepository, PgMessageRepository, PgUserRepository,
};
use flora_core::rls::{TenantTx, begin_tenant};
use tokio::sync::broadcast::error::RecvError;
use uuid::Uuid;

use crate::AppState;
use crate::realtime::{
    self, DmMessageEventPayload, HubEnvelope, HubTarget, MessageEventPayload, RealtimeEvent,
    resolve_sender_name,
};

/// WebSocket message types for client-server communication.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum WsClientMessage {
    /// Subscribe to a channel's real-time updates.
    Subscribe {
        /// The channel ID to subscribe to.
        channel_id: Uuid,
    },
    /// Unsubscribe from a channel.
    Unsubscribe {
        /// The channel ID to unsubscribe from.
        channel_id: Uuid,
    },
    /// Send a new message to a channel.
    SendMessage {
        /// The channel ID to send the message to.
        channel_id: Uuid,
        /// The message content.
        content: String,
        /// Optional thread ID for replies.
        thread_id: Option<Uuid>,
    },
    /// Subscribe to a direct-message conversation's real-time updates.
    SubscribeDm {
        /// The conversation ID to subscribe to.
        conversation_id: Uuid,
    },
    /// Unsubscribe from a direct-message conversation.
    UnsubscribeDm {
        /// The conversation ID to unsubscribe from.
        conversation_id: Uuid,
    },
    /// Ping to keep connection alive.
    Ping,
}

/// Server-to-client WebSocket messages.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum WsServerMessage {
    /// Confirmation of successful subscription.
    Subscribed {
        /// The channel ID that was subscribed to.
        channel_id: Uuid,
    },
    /// Confirmation of successful unsubscription.
    Unsubscribed {
        /// The channel ID that was unsubscribed from.
        channel_id: Uuid,
    },
    /// A new message received in a subscribed channel.
    NewMessage {
        /// The channel ID where the message was sent.
        channel_id: Uuid,
        /// Canonical message payload.
        message: MessageEventPayload,
    },
    /// A message was edited in a subscribed channel.
    MessageUpdated {
        /// The channel ID where the message was edited.
        channel_id: Uuid,
        /// Canonical message payload.
        message: MessageEventPayload,
    },
    /// A message was deleted in a subscribed channel.
    MessageDeleted {
        /// The channel ID where the message was deleted.
        channel_id: Uuid,
        /// Canonical message payload.
        message: MessageEventPayload,
    },
    /// Confirmation of successful conversation subscription.
    DmSubscribed {
        /// The conversation ID that was subscribed to.
        conversation_id: Uuid,
    },
    /// Confirmation of successful conversation unsubscription.
    DmUnsubscribed {
        /// The conversation ID that was unsubscribed from.
        conversation_id: Uuid,
    },
    /// A new direct message received in a subscribed conversation.
    NewDirectMessage {
        /// The conversation ID where the message was sent.
        conversation_id: Uuid,
        /// Canonical direct-message payload.
        message: DmMessageEventPayload,
    },
    /// A direct message was edited in a subscribed conversation.
    DirectMessageUpdated {
        /// The conversation ID where the message was edited.
        conversation_id: Uuid,
        /// Canonical direct-message payload.
        message: DmMessageEventPayload,
    },
    /// A direct message was deleted in a subscribed conversation.
    DirectMessageDeleted {
        /// The conversation ID where the message was deleted.
        conversation_id: Uuid,
        /// Canonical direct-message payload.
        message: DmMessageEventPayload,
    },
    /// A user's presence changed (best-effort, in-process only).
    PresenceChanged {
        /// User whose presence changed.
        user_id: Uuid,
        /// Whether the user is now online.
        online: bool,
    },
    /// Message sent confirmation.
    MessageSent {
        /// The unique message ID.
        message_id: Uuid,
        /// The channel ID where the message was sent.
        channel_id: Uuid,
    },
    /// The hub lagged and dropped events for this socket (spec 223): the
    /// client must resync via REST catch-up instead of trusting its stream.
    ResyncRequired {
        /// How many hub events were skipped for this connection.
        skipped: u64,
    },
    /// Pong response to ping.
    Pong,
    /// Error message.
    Error {
        /// Error code identifier.
        code: String,
        /// Human-readable error message.
        message: String,
    },
}

/// Query parameters for WebSocket authentication fallback.
#[derive(Debug, serde::Deserialize)]
pub struct WsTokenQuery {
    /// Bearer token provided as query parameter for browser clients.
    pub token: Option<String>,
}

/// Maximum age of a cached session revalidation for an established socket.
const SESSION_REVALIDATION_TTL: Duration = Duration::from_secs(30);

/// Revalidates a WebSocket token against the DB-backed session authority.
///
/// Compares the verified identity and organization with the values captured at
/// handshake time so a revoked, expired or reassigned session cannot keep using
/// an established socket. The token itself is never logged.
///
/// # Errors
///
/// Returns `StatusCode::UNAUTHORIZED` when the token, session, identity or
/// organization is invalid, and propagates `StatusCode::INTERNAL_SERVER_ERROR`
/// when the session store is unavailable.
pub async fn verify_ws_session(
    token: &str,
    state: &AppState,
    user_id: Uuid,
    org_id: Uuid,
) -> Result<(), StatusCode> {
    let verified = crate::extractors::auth::verify_bearer_token(token, state)
        .await
        .map_err(|(status, _)| status)?;

    if verified.user_id != user_id || verified.organization_id != org_id {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Session validity is not membership: the organization must still contain
    // the user (revocation can remove the membership while the session lives).
    crate::tenant::ensure_session_member(state, org_id, user_id)
        .await
        .map_err(|error| match error {
            flora_core::error::Error::Forbidden(_) => StatusCode::FORBIDDEN,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    Ok(())
}

/// Handles WebSocket upgrade and connection.
///
/// Validates the bearer token against DB-backed session authority before upgrade
/// and enforces organization-scoped isolation for WebSocket operations.
pub async fn websocket_handler(
    ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<WsTokenQuery>,
) -> Response {
    // Reject present-but-unlisted/opaque origins before any auth or DB work.
    if !origin_allowed(&headers, &state.config.app.cors_origins) {
        tracing::warn!("WebSocket origin rejected");
        return StatusCode::FORBIDDEN.into_response();
    }

    // Validate session authority first so invalid auth returns 401 (not 426).
    let (token, user_id, org_id) = match extract_org_context(&headers, &params, &state).await {
        Ok(ctx) => ctx,
        Err(status) => {
            tracing::warn!("WebSocket connection rejected");
            return Response::builder()
                .status(status)
                .body(axum::body::Body::empty())
                .unwrap_or_else(|_| Response::new(axum::body::Body::empty()));
        }
    };

    let ws = match ws {
        Ok(ws) => ws,
        Err(rejection) => {
            tracing::warn!("WebSocket upgrade rejected after authentication");
            return rejection.into_response();
        }
    };

    tracing::info!(user_id = %user_id, org_id = %org_id, "WebSocket connection established");

    ws.on_upgrade(move |socket| handle_socket(socket, state, token, user_id, org_id))
}

/// Resolves a bearer token from supported transports.
///
/// Prefers the `Authorization: Bearer <token>` header when present.
fn resolve_ws_token<'a>(headers: &'a HeaderMap, params: &'a WsTokenQuery) -> Option<&'a str> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .or(params.token.as_deref())
}

/// Returns `true` when a handshake carries no `Origin` (native/non-browser client)
/// or when a present `Origin` exactly matches the configured CORS allowlist.
///
/// `Origin: null` (opaque origin) is denied unless explicitly configured. `AppConfig::validate()`
/// forbids `*`, so this predicate and `cors_layer` cannot disagree about any configured entry.
#[must_use]
fn origin_allowed(headers: &HeaderMap, allowed: &[String]) -> bool {
    let Some(value) = headers.get(axum::http::header::ORIGIN) else {
        return true;
    };
    let Ok(value) = value.to_str() else {
        return false;
    };
    allowed.iter().any(|entry| entry.as_str() == value)
}

/// Extracts the verified token and user/organization context from a DB-backed session.
///
/// The token is owned by the caller so it can be revalidated after the handshake;
/// nil organizations are rejected for WebSocket connections.
async fn extract_org_context(
    headers: &HeaderMap,
    params: &WsTokenQuery,
    state: &AppState,
) -> Result<(String, Uuid, Uuid), StatusCode> {
    let Some(token) = resolve_ws_token(headers, params) else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    let verified = crate::extractors::auth::verify_bearer_token(token, state)
        .await
        .map_err(|(status, _)| status)?;

    if verified.organization_id.is_nil() {
        return Err(StatusCode::UNAUTHORIZED);
    }

    crate::tenant::ensure_session_member(state, verified.organization_id, verified.user_id)
        .await
        .map_err(|error| match error {
            flora_core::error::Error::Forbidden(_) => StatusCode::FORBIDDEN,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    Ok((token.to_owned(), verified.user_id, verified.organization_id))
}

/// Helper function to send a WebSocket message to the client.
async fn send_ws_response(
    socket: &mut WebSocket,
    response: WsServerMessage,
) -> Result<(), flora_core::error::Error> {
    let resp_text = serde_json::to_string(&response).map_err(|e| {
        tracing::error!(error = %e, "Failed to serialize WebSocket response");
        flora_core::error::Error::IoError(std::io::Error::other(e))
    })?;
    socket
        .send(axum::extract::ws::Message::Text(resp_text.into()))
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "Failed to send WebSocket response");
            flora_core::error::Error::IoError(std::io::Error::other(e))
        })?;
    Ok(())
}

async fn finish_tenant_tx<T>(
    mut tx: TenantTx<'_>,
    outcome: flora_core::error::Result<T>,
) -> flora_core::error::Result<T> {
    match outcome {
        Ok(value) => {
            tx.reassert().await?;
            tx.commit().await?;
            Ok(value)
        }
        Err(err) => {
            let _ = tx.rollback().await;
            Err(err)
        }
    }
}

/// Validate that a channel belongs to the user's organization inside a tenant transaction.
async fn validate_channel_ownership(state: &AppState, channel_id: Uuid, org_id: Uuid) -> bool {
    if org_id.is_nil() {
        return false;
    }
    let mut tx = match begin_tenant(&state.db_pool, org_id).await {
        Ok(tx) => tx,
        Err(e) => {
            tracing::warn!(%channel_id, error = %e, "Failed to start tenant transaction for channel check");
            return false;
        }
    };
    let outcome = PgChannelRepository::find_by_id_in_tx(tx.executor(), channel_id).await;
    match finish_tenant_tx(tx, outcome).await {
        Ok(Some(channel)) => channel.organization_id == org_id,
        Ok(None) => false,
        Err(e) => {
            tracing::warn!(%channel_id, error = %e, "Database error validating channel");
            false
        }
    }
}

/// Validate that the user is a participant of the conversation in their organization
/// inside a tenant transaction.
async fn validate_dm_participant(
    state: &AppState,
    conversation_id: Uuid,
    org_id: Uuid,
    user_id: Uuid,
) -> bool {
    if org_id.is_nil() {
        return false;
    }
    let mut tx = match begin_tenant(&state.db_pool, org_id).await {
        Ok(tx) => tx,
        Err(e) => {
            tracing::warn!(%conversation_id, error = %e, "Failed to start tenant transaction for DM check");
            return false;
        }
    };
    let outcome =
        PgDmRepository::find_for_participant_in_tx(tx.executor(), org_id, conversation_id, user_id)
            .await;
    match finish_tenant_tx(tx, outcome).await {
        Ok(Some(_)) => true,
        Ok(None) => false,
        Err(e) => {
            tracing::warn!(%conversation_id, error = %e, "Database error validating DM conversation");
            false
        }
    }
}

// 186: WebSocket posting uses the canonical message-write slice.
const WS_MESSAGE_WRITE_PERMISSIONS: &[Permission] = flora_core::models::role::policy::MESSAGE_WRITE;

enum PersistWsOutcome {
    Forbidden,
    InsufficientPermissions,
    Saved(Message),
}

async fn persist_ws_message_in_tx(
    state: &AppState,
    channel_id: Uuid,
    org_id: Uuid,
    user_id: Uuid,
    content: &str,
    thread_id: Option<Uuid>,
) -> flora_core::error::Result<PersistWsOutcome> {
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        let Some(channel) =
            PgChannelRepository::find_by_id_in_tx(tx.executor(), channel_id).await?
        else {
            return Ok(PersistWsOutcome::Forbidden);
        };
        if channel.organization_id != org_id {
            return Ok(PersistWsOutcome::Forbidden);
        }
        // 181: WebSocket posting enforces the same write permission as HTTP.
        match crate::tenant::ensure_any_permission_in_tx(
            &*state,
            tx.executor(),
            org_id,
            user_id,
            WS_MESSAGE_WRITE_PERMISSIONS,
        )
        .await
        {
            Ok(()) => {}
            Err(CoreError::Forbidden(_)) => return Ok(PersistWsOutcome::InsufficientPermissions),
            Err(err) => return Err(err),
        }
        if let Some(tid) = thread_id {
            crate::routes::channels::validate_thread_parent_in_tx(
                tx.executor(),
                org_id,
                channel_id,
                tid,
            )
            .await?;
        }
        let mut new_msg = Message::new(channel_id, org_id, user_id, content);
        if let Some(tid) = thread_id {
            new_msg.thread_id = Some(tid);
        }
        let saved = PgMessageRepository::create_in_tx(tx.executor(), &new_msg).await?;
        Ok(PersistWsOutcome::Saved(saved))
    }
    .await;
    finish_tenant_tx(tx, outcome).await
}

/// Handle subscription to a channel.
async fn handle_subscribe(
    socket: &mut WebSocket,
    state: &AppState,
    user_id: Uuid,
    org_id: Uuid,
    channel_id: Uuid,
    subscriptions: &mut HashSet<Uuid>,
) {
    if !validate_channel_ownership(state, channel_id, org_id).await {
        tracing::warn!(%user_id, %org_id, %channel_id, "Subscription rejected: channel not accessible");
        let response = WsServerMessage::Error {
            code: "FORBIDDEN".to_string(),
            message: "Channel does not belong to your organization".to_string(),
        };
        let _ = send_ws_response(socket, response).await;
        return;
    }
    let _ = subscriptions.insert(channel_id);
    tracing::info!(%user_id, %org_id, %channel_id, "Subscribed to channel");
    let response = WsServerMessage::Subscribed { channel_id };
    let _ = send_ws_response(socket, response).await;
}

/// Handle unsubscription from a channel.
async fn handle_unsubscribe(
    socket: &mut WebSocket,
    user_id: Uuid,
    org_id: Uuid,
    channel_id: Uuid,
    subscriptions: &mut HashSet<Uuid>,
) {
    let _ = subscriptions.remove(&channel_id);
    tracing::info!(%user_id, %org_id, %channel_id, "Unsubscribed from channel");
    let response = WsServerMessage::Unsubscribed { channel_id };
    let _ = send_ws_response(socket, response).await;
}

/// Handle subscription to a direct-message conversation.
async fn handle_subscribe_dm(
    socket: &mut WebSocket,
    state: &AppState,
    user_id: Uuid,
    org_id: Uuid,
    conversation_id: Uuid,
    dm_subscriptions: &mut HashSet<Uuid>,
) {
    if !validate_dm_participant(state, conversation_id, org_id, user_id).await {
        tracing::warn!(
            %user_id,
            %org_id,
            %conversation_id,
            "DM subscription rejected: not a participant"
        );
        let response = WsServerMessage::Error {
            code: "FORBIDDEN".to_string(),
            message: "Conversation is not accessible".to_string(),
        };
        let _ = send_ws_response(socket, response).await;
        return;
    }
    let _ = dm_subscriptions.insert(conversation_id);
    tracing::info!(%user_id, %org_id, %conversation_id, "Subscribed to DM conversation");
    let response = WsServerMessage::DmSubscribed { conversation_id };
    let _ = send_ws_response(socket, response).await;
}

/// Handle unsubscription from a direct-message conversation.
async fn handle_unsubscribe_dm(
    socket: &mut WebSocket,
    user_id: Uuid,
    org_id: Uuid,
    conversation_id: Uuid,
    dm_subscriptions: &mut HashSet<Uuid>,
) {
    let _ = dm_subscriptions.remove(&conversation_id);
    tracing::info!(%user_id, %org_id, %conversation_id, "Unsubscribed from DM conversation");
    let response = WsServerMessage::DmUnsubscribed { conversation_id };
    let _ = send_ws_response(socket, response).await;
}

/// Handle sending a message to a channel.
#[expect(
    clippy::too_many_lines,
    reason = "empty-content check, persist dispatch and best-effort publish share one error path"
)]
async fn handle_send_message(
    socket: &mut WebSocket,
    state: &AppState,
    user_id: Uuid,
    org_id: Uuid,
    channel_id: Uuid,
    content: String,
    thread_id: Option<Uuid>,
) {
    if content.trim().is_empty() {
        let response = WsServerMessage::Error {
            code: "EMPTY_CONTENT".to_string(),
            message: "Message content cannot be empty".to_string(),
        };
        let _ = send_ws_response(socket, response).await;
        return;
    }

    // Validate channel ownership and persist message in a single tenant transaction (FR-035)
    let created =
        match persist_ws_message_in_tx(state, channel_id, org_id, user_id, &content, thread_id)
            .await
        {
            Ok(PersistWsOutcome::Saved(saved)) => saved,
            Ok(PersistWsOutcome::InsufficientPermissions) => {
                let response = WsServerMessage::Error {
                    code: "FORBIDDEN".to_string(),
                    message: "Insufficient permissions".to_string(),
                };
                let _ = send_ws_response(socket, response).await;
                return;
            }
            Ok(PersistWsOutcome::Forbidden) => {
                tracing::warn!(
                    %user_id,
                    %org_id,
                    %channel_id,
                    "Cross-organization WebSocket message rejected"
                );
                let response = WsServerMessage::Error {
                    code: "FORBIDDEN".to_string(),
                    message: "Channel does not belong to your organization".to_string(),
                };
                let _ = send_ws_response(socket, response).await;
                return;
            }
            Err(e @ flora_core::error::Error::Validation { .. }) => {
                tracing::warn!(error = %e, "WebSocket message rejected by validation");
                let response = WsServerMessage::Error {
                    code: "INVALID_THREAD".to_string(),
                    message: "Parent message not available".to_string(),
                };
                let _ = send_ws_response(socket, response).await;
                return;
            }
            Err(e) => {
                tracing::error!(error = %e, "Failed to persist WebSocket message");
                let response = WsServerMessage::Error {
                    code: "INTERNAL".to_string(),
                    message: "Failed to persist message".to_string(),
                };
                let _ = send_ws_response(socket, response).await;
                return;
            }
        };

    // Best-effort Valkey publish (optional, non-authoritative)
    if let Some(ref ms) = state.messaging_service {
        let valkey_msg = flora_messaging::Message {
            channel_id,
            organization_id: org_id,
            sender_id: user_id,
            content: content.clone(),
            thread_id,
        };
        if let Err(e) = ms.publish(valkey_msg).await {
            tracing::warn!(error = %e, "Valkey publish failed");
        }
    }

    // Emit canonical realtime event for subscribed peers (best-effort author enrichment).
    // Tenant-bound lookup (spec 217): pool-direct reads see zero rows under
    // FORCE RLS with no GUC once the pool flips to flora_app.
    let user_repo = PgUserRepository::new((*state.db_pool).clone());
    let author = match begin_tenant(&state.db_pool, org_id).await {
        Ok(mut tx) => match user_repo.find_by_id_in_tx(tx.executor(), user_id).await {
            Ok(found) => {
                let _rollback = tx.rollback().await;
                found
            }
            Err(e) => {
                tracing::warn!(error = %e, %user_id, "Best-effort WS author lookup failed");
                let _rollback = tx.rollback().await;
                None
            }
        },
        Err(e) => {
            tracing::warn!(error = %e, %user_id, "Best-effort WS author lookup failed");
            None
        }
    };
    let sender_name = author
        .as_ref()
        .and_then(|u| resolve_sender_name(&u.display_name, &u.email));
    let sender_avatar_url = author.and_then(|u| u.avatar_url);

    let payload = MessageEventPayload {
        id: created.id.to_string(),
        channel_id: created.channel_id.to_string(),
        sender_id: created.sender_id.to_string(),
        sender_name,
        sender_avatar_url,
        content: created.content.clone(),
        thread_id: created.thread_id.map(|id| id.to_string()),
        is_edited: created.is_edited,
        created_at: created.created_at.to_rfc3339(),
        updated_at: created.updated_at.to_rfc3339(),
    };
    realtime::publish(
        &state.realtime_hub,
        HubEnvelope::new(
            org_id,
            channel_id,
            RealtimeEvent::NewMessage {
                channel_id,
                message: payload,
            },
        ),
    );

    let response = WsServerMessage::MessageSent {
        message_id: created.id,
        channel_id,
    };
    let _ = send_ws_response(socket, response).await;
}

/// Handle ping message.
async fn handle_ping(socket: &mut WebSocket) {
    let response = WsServerMessage::Pong;
    let _ = send_ws_response(socket, response).await;
}

/// Handle parse error for WebSocket messages.
async fn handle_parse_error(
    socket: &mut WebSocket,
    user_id: Uuid,
    org_id: Uuid,
    error: serde_json::Error,
) {
    tracing::warn!(%user_id, %org_id, error = %error, "Failed to parse WebSocket message");
    let response = WsServerMessage::Error {
        code: "PARSE_ERROR".to_string(),
        message: "Invalid message format".to_string(),
    };
    let _ = send_ws_response(socket, response).await;
}

/// Dispatches a parsed client message; ping is handled before session revalidation.
async fn handle_client_message(
    socket: &mut WebSocket,
    state: &AppState,
    user_id: Uuid,
    org_id: Uuid,
    subscriptions: &mut HashSet<Uuid>,
    dm_subscriptions: &mut HashSet<Uuid>,
    client_msg: WsClientMessage,
) {
    match client_msg {
        WsClientMessage::Subscribe { channel_id } => {
            handle_subscribe(socket, state, user_id, org_id, channel_id, subscriptions).await;
        }
        WsClientMessage::Unsubscribe { channel_id } => {
            handle_unsubscribe(socket, user_id, org_id, channel_id, subscriptions).await;
        }
        WsClientMessage::SendMessage {
            channel_id,
            content,
            thread_id,
        } => {
            handle_send_message(
                socket, state, user_id, org_id, channel_id, content, thread_id,
            )
            .await;
        }
        WsClientMessage::SubscribeDm { conversation_id } => {
            handle_subscribe_dm(
                socket,
                state,
                user_id,
                org_id,
                conversation_id,
                dm_subscriptions,
            )
            .await;
        }
        WsClientMessage::UnsubscribeDm { conversation_id } => {
            handle_unsubscribe_dm(socket, user_id, org_id, conversation_id, dm_subscriptions).await;
        }
        WsClientMessage::Ping => {
            handle_ping(socket).await;
        }
    }
}

/// Returns `true` when a hub envelope belongs to the connection's organization.
///
/// The hub is process-wide: every socket receives every envelope, so this
/// tenant filter is the isolation boundary for WebSocket delivery.
#[must_use]
fn envelope_belongs_to_org(envelope: &HubEnvelope, org_id: Uuid) -> bool {
    envelope.organization_id == org_id
}

async fn forward_hub_event(
    socket: &mut WebSocket,
    org_id: Uuid,
    subscriptions: &HashSet<Uuid>,
    dm_subscriptions: &HashSet<Uuid>,
    envelope: HubEnvelope,
) -> bool {
    if !envelope_belongs_to_org(&envelope, org_id) {
        return true;
    }
    let response = match envelope.target {
        HubTarget::Channel(channel_id) => {
            if !subscriptions.contains(&channel_id) {
                return true;
            }
            match envelope.event {
                RealtimeEvent::NewMessage { message, .. } => WsServerMessage::NewMessage {
                    channel_id,
                    message,
                },
                RealtimeEvent::MessageUpdated { message, .. } => WsServerMessage::MessageUpdated {
                    channel_id,
                    message,
                },
                RealtimeEvent::MessageDeleted { message, .. } => WsServerMessage::MessageDeleted {
                    channel_id,
                    message,
                },
                RealtimeEvent::NewDirectMessage { .. }
                | RealtimeEvent::DirectMessageUpdated { .. }
                | RealtimeEvent::DirectMessageDeleted { .. }
                | RealtimeEvent::PresenceChanged { .. } => return true,
            }
        }
        HubTarget::Conversation(conversation_id) => {
            if !dm_subscriptions.contains(&conversation_id) {
                return true;
            }
            match envelope.event {
                RealtimeEvent::NewDirectMessage { message, .. } => {
                    WsServerMessage::NewDirectMessage {
                        conversation_id,
                        message,
                    }
                }
                RealtimeEvent::DirectMessageUpdated { message, .. } => {
                    WsServerMessage::DirectMessageUpdated {
                        conversation_id,
                        message,
                    }
                }
                RealtimeEvent::DirectMessageDeleted { message, .. } => {
                    WsServerMessage::DirectMessageDeleted {
                        conversation_id,
                        message,
                    }
                }
                _ => return true,
            }
        }
        HubTarget::Organization => match envelope.event {
            RealtimeEvent::PresenceChanged { user_id, online } => {
                WsServerMessage::PresenceChanged { user_id, online }
            }
            _ => return true,
        },
    };
    send_ws_response(socket, response).await.is_ok()
}

/// Sends a generic session-invalid envelope and closes with policy code 1008.
async fn close_invalid_session(socket: &mut WebSocket) {
    let response = WsServerMessage::Error {
        code: "SESSION_INVALID".to_string(),
        message: "Invalid or expired session".to_string(),
    };
    let _ = send_ws_response(socket, response).await;

    let close = CloseFrame {
        code: 1008,
        reason: Utf8Bytes::from("SESSION_INVALID"),
    };
    let _ = socket
        .send(axum::extract::ws::Message::Close(Some(close)))
        .await;
}

/// Revalidates the retained token at most once per TTL window.
///
/// Returns `false` only when the session is no longer authorized; service
/// failures are logged and leave the socket open.
/// Whether a revalidation status must close the live socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RevalidationAction {
    Keep,
    Close,
}

const fn revalidation_action(status: StatusCode) -> RevalidationAction {
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => RevalidationAction::Close,
        _ => RevalidationAction::Keep,
    }
}

async fn revalidate_before_action(
    socket: &mut WebSocket,
    token: &str,
    state: &AppState,
    user_id: Uuid,
    org_id: Uuid,
    last_verified: &mut Instant,
) -> bool {
    if last_verified.elapsed() < SESSION_REVALIDATION_TTL {
        return true;
    }
    *last_verified = Instant::now();

    match verify_ws_session(token, state, user_id, org_id).await {
        Ok(()) => true,
        Err(status) if revalidation_action(status) == RevalidationAction::Close => {
            // 401 (session revoked/expired) and 403 (membership revoked) must
            // stop the socket; other statuses are transient and keep it open.
            tracing::warn!(%user_id, %org_id, %status, "WebSocket session or membership invalid after handshake");
            close_invalid_session(socket).await;
            false
        }
        Err(status) => {
            tracing::warn!(%user_id, %org_id, %status, "WebSocket session revalidation unavailable");
            true
        }
    }
}

/// Handles an established WebSocket connection.
async fn handle_socket(
    mut socket: WebSocket,
    state: AppState,
    token: String,
    user_id: Uuid,
    org_id: Uuid,
) {
    tracing::info!(%user_id, %org_id, "WebSocket connection handled");

    let mut subscriptions: HashSet<Uuid> = HashSet::new();
    let mut dm_subscriptions: HashSet<Uuid> = HashSet::new();
    let mut hub_rx = state.realtime_hub.subscribe();
    let mut last_verified = Instant::now();

    if state.presence.enter(user_id) {
        realtime::publish(
            &state.realtime_hub,
            HubEnvelope::for_org(
                org_id,
                RealtimeEvent::PresenceChanged {
                    user_id,
                    online: true,
                },
            ),
        );
    }

    loop {
        tokio::select! {
            biased;
            recv = socket.recv() => {
                let Some(msg) = recv else { break; };
                let msg = match msg {
                    Ok(m) => m,
                    Err(e) => {
                        tracing::error!(%user_id, %org_id, error = %e, "WebSocket error");
                        break;
                    }
                };

                if let axum::extract::ws::Message::Text(text) = msg {
                    let parsed = serde_json::from_str::<WsClientMessage>(&text);
                    if !matches!(&parsed, Ok(WsClientMessage::Ping))
                        && !revalidate_before_action(
                            &mut socket, &token, &state, user_id, org_id, &mut last_verified,
                        ).await
                    {
                        break;
                    }
                    match parsed {
                        Ok(WsClientMessage::Ping) => {
                            handle_ping(&mut socket).await;
                        }
                        Ok(client_msg) => {
                            handle_client_message(
                                &mut socket, &state, user_id, org_id, &mut subscriptions,
                                &mut dm_subscriptions, client_msg,
                            ).await;
                        }
                        Err(e) => {
                            handle_parse_error(&mut socket, user_id, org_id, e).await;
                        }
                    }
                }
            }
            hub = hub_rx.recv() => {
                match hub {
                    Ok(envelope) => {
                        if !revalidate_before_action(
                            &mut socket, &token, &state, user_id, org_id, &mut last_verified,
                        ).await {
                            break;
                        }
                        if !forward_hub_event(
                            &mut socket, org_id, &subscriptions, &dm_subscriptions, envelope,
                        ).await {
                            break;
                        }
                    }
                    Err(RecvError::Lagged(skipped)) => {
                        tracing::warn!(%user_id, %org_id, skipped, "WebSocket hub lagged; client should catch up");
                        let response = WsServerMessage::ResyncRequired { skipped };
                        if send_ws_response(&mut socket, response).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        }
    }

    if state.presence.leave(user_id) {
        realtime::publish(
            &state.realtime_hub,
            HubEnvelope::for_org(
                org_id,
                RealtimeEvent::PresenceChanged {
                    user_id,
                    online: false,
                },
            ),
        );
    }

    tracing::info!(%user_id, %org_id, "WebSocket connection closed");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderMap;

    #[test]
    fn envelope_from_other_organization_is_not_forwarded() {
        let org_a = Uuid::now_v7();
        let org_b = Uuid::now_v7();
        let envelope = HubEnvelope::for_org(
            org_b,
            RealtimeEvent::PresenceChanged {
                user_id: Uuid::now_v7(),
                online: true,
            },
        );
        assert!(envelope_belongs_to_org(&envelope, org_b));
        assert!(!envelope_belongs_to_org(&envelope, org_a));
    }

    #[test]
    fn forbidden_and_unauthorized_revalidation_close_the_socket() {
        assert_eq!(
            revalidation_action(StatusCode::UNAUTHORIZED),
            RevalidationAction::Close
        );
        assert_eq!(
            revalidation_action(StatusCode::FORBIDDEN),
            RevalidationAction::Close
        );
        assert_eq!(
            revalidation_action(StatusCode::INTERNAL_SERVER_ERROR),
            RevalidationAction::Keep
        );
    }

    #[test]
    fn test_ws_message_serialization() {
        let msg = WsClientMessage::Subscribe {
            channel_id: Uuid::now_v7(),
        };
        let json = serde_json::to_string(&msg).unwrap_or_else(|_| String::new());
        assert!(json.contains("Subscribe"));
    }

    #[test]
    fn test_ws_send_message_serialization() {
        let channel_id = Uuid::now_v7();
        let msg = WsClientMessage::SendMessage {
            channel_id,
            content: "Hello team!".to_string(),
            thread_id: None,
        };
        let json = serde_json::to_string(&msg).unwrap_or_default();
        assert!(json.contains("SendMessage"));
        assert!(json.contains("Hello team!"));
    }

    #[test]
    fn test_ws_server_message_serialization() {
        let msg = WsServerMessage::Pong;
        let json = serde_json::to_string(&msg).unwrap_or_default();
        assert!(json.contains("Pong"));

        let err = WsServerMessage::Error {
            code: "FORBIDDEN".to_string(),
            message: "Access denied".to_string(),
        };
        let err_json = serde_json::to_string(&err).unwrap_or_default();
        assert!(err_json.contains("FORBIDDEN"));
    }

    #[test]
    fn test_ws_resync_required_serialization() {
        let msg = WsServerMessage::ResyncRequired { skipped: 42 };
        let json = serde_json::to_string(&msg).unwrap_or_default();
        assert!(json.contains("\"ResyncRequired\""), "json: {json}");
        assert!(json.contains("\"skipped\":42"), "json: {json}");
    }

    #[test]
    fn test_ws_presence_changed_round_trip() {
        let user_id = Uuid::now_v7();
        let msg = WsServerMessage::PresenceChanged {
            user_id,
            online: true,
        };
        let json = serde_json::to_string(&msg).unwrap_or_default();
        assert!(json.contains("PresenceChanged"));
        assert!(json.contains(&user_id.to_string()));

        let parsed: WsServerMessage = match serde_json::from_str(&json) {
            Ok(value) => value,
            Err(_) => return,
        };
        let WsServerMessage::PresenceChanged {
            user_id: parsed_id,
            online,
        } = parsed
        else {
            return;
        };
        assert_eq!(parsed_id, user_id);
        assert!(online);
    }

    #[test]
    fn test_ws_subscribe_dm_round_trip() {
        let conversation_id = Uuid::now_v7();
        let msg = WsClientMessage::SubscribeDm { conversation_id };
        let json = serde_json::to_string(&msg).unwrap_or_default();
        assert!(json.contains("SubscribeDm"));
        assert!(json.contains(&conversation_id.to_string()));

        let parsed: WsClientMessage = match serde_json::from_str(&json) {
            Ok(value) => value,
            Err(_) => return,
        };
        assert!(matches!(parsed, WsClientMessage::SubscribeDm { .. }));
        let WsClientMessage::SubscribeDm {
            conversation_id: parsed_id,
        } = parsed
        else {
            return;
        };
        assert_eq!(parsed_id, conversation_id);
    }

    #[test]
    fn test_ws_dm_subscribed_round_trip() {
        let conversation_id = Uuid::now_v7();
        let msg = WsServerMessage::DmSubscribed { conversation_id };
        let json = serde_json::to_string(&msg).unwrap_or_default();
        assert!(json.contains("DmSubscribed"));

        let parsed: WsServerMessage = match serde_json::from_str(&json) {
            Ok(value) => value,
            Err(_) => return,
        };
        assert!(matches!(parsed, WsServerMessage::DmSubscribed { .. }));
        let WsServerMessage::DmSubscribed {
            conversation_id: parsed_id,
        } = parsed
        else {
            return;
        };
        assert_eq!(parsed_id, conversation_id);
    }

    #[test]
    fn test_ws_new_direct_message_round_trip() {
        let conversation_id = Uuid::now_v7();
        let message = DmMessageEventPayload {
            id: Uuid::now_v7().to_string(),
            conversation_id: conversation_id.to_string(),
            sender_id: Uuid::now_v7().to_string(),
            sender_name: Some("Bob".to_string()),
            sender_avatar_url: Some("https://example.test/bob.png".to_string()),
            content: "hello".to_string(),
            attachment_name: None,
            attachment_mime: None,
            attachment_size_bytes: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        };
        let msg = WsServerMessage::NewDirectMessage {
            conversation_id,
            message: message.clone(),
        };
        let json = serde_json::to_string(&msg).unwrap_or_default();
        assert!(json.contains("NewDirectMessage"));
        for field in [
            "id",
            "conversation_id",
            "sender_id",
            "sender_name",
            "sender_avatar_url",
            "content",
            "created_at",
            "updated_at",
        ] {
            assert!(json.contains(field), "missing {field} in {json}");
        }

        let parsed: WsServerMessage = match serde_json::from_str(&json) {
            Ok(value) => value,
            Err(_) => return,
        };
        assert!(matches!(parsed, WsServerMessage::NewDirectMessage { .. }));
        let WsServerMessage::NewDirectMessage {
            conversation_id: parsed_id,
            message: parsed_message,
        } = parsed
        else {
            return;
        };
        assert_eq!(parsed_id, conversation_id);
        assert_eq!(parsed_message.id, message.id);
        assert_eq!(parsed_message.sender_name, message.sender_name);
        assert_eq!(parsed_message.sender_avatar_url, message.sender_avatar_url);
        assert_eq!(parsed_message.content, message.content);
    }

    #[test]
    fn test_ws_direct_message_updated_round_trip() {
        let conversation_id = Uuid::now_v7();
        let message = DmMessageEventPayload {
            id: Uuid::now_v7().to_string(),
            conversation_id: conversation_id.to_string(),
            sender_id: Uuid::now_v7().to_string(),
            sender_name: Some("Bob".to_string()),
            sender_avatar_url: None,
            content: "edited".to_string(),
            attachment_name: None,
            attachment_mime: None,
            attachment_size_bytes: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-02T00:00:00Z".to_string(),
        };
        let msg = WsServerMessage::DirectMessageUpdated {
            conversation_id,
            message: message.clone(),
        };
        let json = serde_json::to_string(&msg).unwrap_or_default();
        assert!(json.contains("DirectMessageUpdated"));

        let parsed: WsServerMessage = match serde_json::from_str(&json) {
            Ok(value) => value,
            Err(_) => return,
        };
        assert!(matches!(
            parsed,
            WsServerMessage::DirectMessageUpdated { .. }
        ));
        let WsServerMessage::DirectMessageUpdated {
            conversation_id: parsed_id,
            message: parsed_message,
        } = parsed
        else {
            return;
        };
        assert_eq!(parsed_id, conversation_id);
        assert_eq!(parsed_message.id, message.id);
        assert_eq!(parsed_message.content, message.content);
        assert_eq!(parsed_message.updated_at, message.updated_at);
    }

    #[test]
    fn test_ws_direct_message_deleted_round_trip() {
        let conversation_id = Uuid::now_v7();
        let message = DmMessageEventPayload {
            id: Uuid::now_v7().to_string(),
            conversation_id: conversation_id.to_string(),
            sender_id: Uuid::now_v7().to_string(),
            sender_name: None,
            sender_avatar_url: None,
            content: "to delete".to_string(),
            attachment_name: None,
            attachment_mime: None,
            attachment_size_bytes: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        };
        let msg = WsServerMessage::DirectMessageDeleted {
            conversation_id,
            message: message.clone(),
        };
        let json = serde_json::to_string(&msg).unwrap_or_default();
        assert!(json.contains("DirectMessageDeleted"));

        let parsed: WsServerMessage = match serde_json::from_str(&json) {
            Ok(value) => value,
            Err(_) => return,
        };
        assert!(matches!(
            parsed,
            WsServerMessage::DirectMessageDeleted { .. }
        ));
        let WsServerMessage::DirectMessageDeleted {
            conversation_id: parsed_id,
            message: parsed_message,
        } = parsed
        else {
            return;
        };
        assert_eq!(parsed_id, conversation_id);
        assert_eq!(parsed_message.id, message.id);
        assert_eq!(parsed_message.content, message.content);
    }

    #[test]
    fn test_resolve_ws_token_prefers_header() {
        let mut headers = HeaderMap::new();
        let _ = headers.insert(
            axum::http::header::AUTHORIZATION,
            axum::http::HeaderValue::from_static("Bearer header-token"),
        );
        let params = WsTokenQuery {
            token: Some("query-token".to_string()),
        };

        assert_eq!(resolve_ws_token(&headers, &params), Some("header-token"));
    }

    #[test]
    fn test_resolve_ws_token_falls_back_to_query() {
        let headers = HeaderMap::new();
        let params = WsTokenQuery {
            token: Some("query-token".to_string()),
        };

        assert_eq!(resolve_ws_token(&headers, &params), Some("query-token"));
    }

    #[test]
    fn test_resolve_ws_token_missing() {
        let headers = HeaderMap::new();
        let params = WsTokenQuery { token: None };

        assert_eq!(resolve_ws_token(&headers, &params), None);
    }

    #[test]
    fn origin_allowed_accepts_allowlisted_origins() {
        let mut headers = HeaderMap::new();
        let _ = headers.insert(
            axum::http::header::ORIGIN,
            axum::http::HeaderValue::from_static("tauri://localhost"),
        );
        let allowed = vec![
            "http://127.0.0.1:4173".to_owned(),
            "tauri://localhost".to_owned(),
            "http://tauri.localhost".to_owned(),
        ];
        assert!(origin_allowed(&headers, &allowed));
    }

    #[test]
    fn origin_allowed_rejects_unlisted_and_null_origins() {
        let allowed = vec!["http://127.0.0.1:4173".to_owned()];
        for raw in ["https://evil.example", "null"] {
            let mut headers = HeaderMap::new();
            let _ = headers.insert(
                axum::http::header::ORIGIN,
                axum::http::HeaderValue::from_static(raw),
            );
            assert!(
                !origin_allowed(&headers, &allowed),
                "origin {raw} must be denied"
            );
        }
    }

    #[test]
    fn origin_allowed_accepts_missing_origin() {
        let headers = HeaderMap::new();
        let allowed = vec!["http://127.0.0.1:4173".to_owned()];
        assert!(origin_allowed(&headers, &allowed));
    }
}
