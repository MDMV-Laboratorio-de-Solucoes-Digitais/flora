import { ApiClient } from './client';

export interface ApiDmConversation {
	id: string;
	peer_id: string;
	peer_name: string;
	peer_avatar_url: string | null;
	last_message_preview: string | null;
	last_message_at: string | null;
	updated_at: string;
	unread_count: number;
}

export interface ApiDmOpenedConversation {
	id: string;
	peer_id: string;
	peer_name: string;
	peer_avatar_url: string | null;
	created_at: string;
}

export interface ApiDmMessage {
	id: string;
	conversation_id: string;
	sender_id: string;
	sender_name: string | null;
	sender_avatar_url: string | null;
	content: string;
	attachment_name?: string | null;
	attachment_mime?: string | null;
	attachment_size_bytes?: number | null;
	created_at: string;
	updated_at: string;
}

export interface DmConversation {
	id: string;
	peerId: string;
	peerName: string;
	peerAvatarUrl: string | null;
	lastMessagePreview: string | null;
	lastMessageAt: string | null;
	updatedAt: string;
	unreadCount: number;
}

export interface DmOpenedConversation {
	id: string;
	peerId: string;
	peerName: string;
	peerAvatarUrl: string | null;
	createdAt: string;
}

export interface DmAttachment {
	name: string;
	mime: string;
	sizeBytes: number;
}

export interface DmMessage {
	id: string;
	conversationId: string;
	senderId: string;
	senderName: string | null;
	senderAvatarUrl: string | null;
	content: string;
	attachment: DmAttachment | null;
	createdAt: string;
	updatedAt: string;
}

function toDmConversation(api: ApiDmConversation): DmConversation {
	return {
		id: api.id,
		peerId: api.peer_id,
		peerName: api.peer_name,
		peerAvatarUrl: api.peer_avatar_url,
		lastMessagePreview: api.last_message_preview,
		lastMessageAt: api.last_message_at,
		updatedAt: api.updated_at,
		unreadCount: api.unread_count
	};
}

function toDmOpenedConversation(api: ApiDmOpenedConversation): DmOpenedConversation {
	return {
		id: api.id,
		peerId: api.peer_id,
		peerName: api.peer_name,
		peerAvatarUrl: api.peer_avatar_url,
		createdAt: api.created_at
	};
}

export function toDmMessage(api: ApiDmMessage): DmMessage {
	return {
		id: api.id,
		conversationId: api.conversation_id,
		senderId: api.sender_id,
		senderName: api.sender_name,
		senderAvatarUrl: api.sender_avatar_url,
		content: api.content,
		attachment:
			api.attachment_name &&
			api.attachment_mime &&
			api.attachment_size_bytes !== undefined &&
			api.attachment_size_bytes !== null
				? {
						name: api.attachment_name,
						mime: api.attachment_mime,
						sizeBytes: api.attachment_size_bytes
					}
				: null,
		createdAt: api.created_at,
		updatedAt: api.updated_at
	};
}

export async function listDms(): Promise<DmConversation[]> {
	const response = await ApiClient.request<{ conversations: ApiDmConversation[] }>('/api/v1/dms');
	return response.conversations.map((conversation) => toDmConversation(conversation));
}

export async function openDm(userId: string): Promise<DmOpenedConversation> {
	const response = await ApiClient.request<ApiDmOpenedConversation>('/api/v1/dms', {
		method: 'POST',
		body: JSON.stringify({ user_id: userId })
	});
	return toDmOpenedConversation(response);
}

export async function listDmMessages(
	id: string,
	after?: string,
	limit = 50,
	before?: string
): Promise<DmMessage[]> {
	const safeLimit = Math.min(100, Math.max(1, Math.trunc(limit)));
	const parameters = new URLSearchParams({ limit: String(safeLimit) });
	if (after) parameters.set('after', after);
	if (before) parameters.set('before', before);
	const response = await ApiClient.request<{ messages: ApiDmMessage[] }>(
		`/api/v1/dms/${encodeURIComponent(id)}/messages?${parameters.toString()}`
	);
	return response.messages.map((message) => toDmMessage(message));
}

export async function sendDmMessage(id: string, content: string): Promise<DmMessage> {
	const response = await ApiClient.request<ApiDmMessage>(
		`/api/v1/dms/${encodeURIComponent(id)}/messages`,
		{
			method: 'POST',
			body: JSON.stringify({ content })
		}
	);
	return toDmMessage(response);
}

export async function editDmMessage(
	conversationId: string,
	messageId: string,
	content: string
): Promise<DmMessage> {
	const response = await ApiClient.request<ApiDmMessage>(
		`/api/v1/dms/${encodeURIComponent(conversationId)}/messages/${encodeURIComponent(messageId)}`,
		{
			method: 'PATCH',
			body: JSON.stringify({ content })
		}
	);
	return toDmMessage(response);
}

export async function markDmRead(conversationId: string): Promise<void> {
	await ApiClient.request<void>(`/api/v1/dms/${encodeURIComponent(conversationId)}/read`, {
		method: 'POST'
	});
}

export async function fetchDmUnreadCount(): Promise<number> {
	const response = await ApiClient.request<{ unread_count: number }>('/api/v1/dms/unread-count');
	return response.unread_count;
}

export interface ApiDmPresence {
	user_id: string;
	online: boolean;
}

export interface DmPresence {
	userId: string;
	online: boolean;
}

export async function getDmPresence(conversationId: string): Promise<DmPresence> {
	const response = await ApiClient.request<ApiDmPresence>(
		`/api/v1/dms/${encodeURIComponent(conversationId)}/presence`
	);
	return { userId: response.user_id, online: response.online };
}

export async function deleteDmMessage(conversationId: string, messageId: string): Promise<void> {
	await ApiClient.request<void>(
		`/api/v1/dms/${encodeURIComponent(conversationId)}/messages/${encodeURIComponent(messageId)}`,
		{ method: 'DELETE' }
	);
}

export async function uploadDmAttachment(
	conversationId: string,
	messageId: string,
	file: File
): Promise<DmMessage> {
	const body = new FormData();
	body.append('file', file, file.name);
	const response = await ApiClient.request<ApiDmMessage>(
		`/api/v1/dms/${encodeURIComponent(conversationId)}/messages/${encodeURIComponent(messageId)}/attachment`,
		{ method: 'POST', body }
	);
	return toDmMessage(response);
}

export async function downloadDmAttachment(
	conversationId: string,
	messageId: string
): Promise<Blob> {
	return ApiClient.downloadBlob(
		`/api/v1/dms/${encodeURIComponent(conversationId)}/messages/${encodeURIComponent(messageId)}/attachment`
	);
}
