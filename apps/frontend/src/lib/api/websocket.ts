import { authState } from '../state/AuthState.svelte';
import { API_BASE_URL, resolveWsBaseUrl } from './client';
import { ApiClient } from './client';
import { messageStore } from '../state/MessageStore.svelte';
import { toMessage, type ApiMessage } from './mappers';
import { logger } from '../utils/logger';

export interface WsMessagePayload {
	id: string;
	channel_id: string;
	sender_id: string;
	sender_name?: string | null;
	sender_avatar_url?: string | null;
	content: string;
	thread_id?: string | null;
	is_edited?: boolean;
	created_at: string;
	updated_at?: string | null;
}

export interface WsDmMessagePayload {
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

export type WsEnvelope =
	| { type: 'Subscribed'; payload?: { channel_id?: string } }
	| { type: 'Unsubscribed'; payload?: { channel_id?: string } }
	| { type: 'NewMessage'; payload?: { channel_id?: string; message?: WsMessagePayload } }
	| { type: 'MessageUpdated'; payload?: { channel_id?: string; message?: WsMessagePayload } }
	| { type: 'MessageDeleted'; payload?: { channel_id?: string; message?: WsMessagePayload } }
	| { type: 'MessageSent'; payload?: { message_id?: string; channel_id?: string } }
	| { type: 'DmSubscribed'; payload?: { conversation_id?: string } }
	| { type: 'DmUnsubscribed'; payload?: { conversation_id?: string } }
	| {
			type: 'NewDirectMessage';
			payload?: { conversation_id?: string; message?: WsDmMessagePayload };
	  }
	| {
			type: 'DirectMessageUpdated';
			payload?: { conversation_id?: string; message?: WsDmMessagePayload };
	  }
	| {
			type: 'DirectMessageDeleted';
			payload?: { conversation_id?: string; message?: WsDmMessagePayload };
	  }
	| { type: 'ResyncRequired'; payload?: { skipped?: number } }
	| { type: 'PresenceChanged'; payload?: { user_id?: string; online?: boolean } }
	| { type: 'Pong'; payload?: Record<string, unknown> }
	| { type: 'Error'; payload?: { code?: string; message?: string } & Record<string, unknown> }
	| { type: string; payload?: unknown };

const MAX_RECONNECT_ATTEMPTS = 8;
const BASE_RECONNECT_MS = 1000;
const MAX_RECONNECT_MS = 15_000;

export function buildWsUrl(baseUrl: string, token: string): string {
	const wsUrl = new URL('/api/v1/ws', baseUrl);
	wsUrl.protocol = wsUrl.protocol === 'https:' ? 'wss:' : 'ws:';
	wsUrl.searchParams.set('token', token);
	return wsUrl.href;
}

export function parseWsEnvelope(raw: string): WsEnvelope | null {
	try {
		const data = JSON.parse(raw) as unknown;
		if (
			!data ||
			typeof data !== 'object' ||
			typeof (data as { type?: unknown }).type !== 'string'
		) {
			return null;
		}
		return data as WsEnvelope;
	} catch {
		return null;
	}
}

export function isAuthFailureClose(event: CloseEvent): boolean {
	if ([1008, 4401, 4403].includes(event.code)) return true;
	const reason = (event.reason || '').toLowerCase();
	return ['unauthorized', 'session', 'forbidden', 'auth'].some((token) => reason.includes(token));
}

export function isAuthFailureEnvelope(envelope: WsEnvelope): boolean {
	if (envelope.type !== 'Error') return false;
	const payload = envelope.payload as { code?: string; message?: string } | undefined;
	const code = (payload?.code || '').toLowerCase();
	const message = (payload?.message || '').toLowerCase();
	return (
		code.includes('unauthorized') ||
		code.includes('auth') ||
		code.includes('session') ||
		message.includes('unauthorized') ||
		message.includes('session')
	);
}

export class WsClient {
	private manualClose = false;
	private authFailureHandled = false;
	private activeChannelId: string | null = null;
	private dmSubscriptions = new Set<string>();
	private dmListeners = new Set<(conversationId: string, message: WsDmMessagePayload) => void>();
	private dmCatchupListeners = new Set<(conversationId: string) => void>();
	private dmUpdateListeners = new Set<
		(conversationId: string, message: WsDmMessagePayload) => void
	>();
	private dmDeleteListeners = new Set<
		(conversationId: string, message: WsDmMessagePayload) => void
	>();
	private presenceListeners = new Set<(userId: string, isOnline: boolean) => void>();

	isConnected = false;
	lastKnownMessageId: string | null = null;
	reconnectTimer: ReturnType<typeof setTimeout> | null = null;
	socket: WebSocket | null = null;
	reconnectAttempts = 0;

	// Shared catch-up used on (re)connect and when the server reports a hub
	// lag (spec 223): active channel via cursor sync, DMs via listeners.
	private runCatchup() {
		if (this.activeChannelId) {
			void this.syncMissedMessages(this.activeChannelId);
		}
		for (const listener of this.dmCatchupListeners) {
			for (const conversationId of this.dmSubscriptions) {
				listener(conversationId);
			}
		}
	}

	private clearReconnectTimer() {
		if (!this.reconnectTimer) {
			return;
		}

		clearTimeout(this.reconnectTimer);
		this.reconnectTimer = null;
	}

	private handleAuthFailure() {
		this.clearReconnectTimer();
		if (this.authFailureHandled) return;
		this.authFailureHandled = true;
		this.reconnectAttempts = MAX_RECONNECT_ATTEMPTS;
		logger.warn('websocket', 'Authentication/session failure; stopping reconnect');
		if (authState.isAuthenticated) {
			authState.lockSession();
		}
	}

	private sendDmSubscribe(conversationId: string) {
		if (!conversationId || !this.socket || this.socket.readyState !== WebSocket.OPEN) return false;
		this.socket.send(
			JSON.stringify({ type: 'SubscribeDm', payload: { conversation_id: conversationId } })
		);
		return true;
	}

	private sendDmUnsubscribe(conversationId: string) {
		if (!conversationId || !this.socket || this.socket.readyState !== WebSocket.OPEN) return false;
		this.socket.send(
			JSON.stringify({ type: 'UnsubscribeDm', payload: { conversation_id: conversationId } })
		);
		return true;
	}

	connect() {
		this.clearReconnectTimer();
		if (
			this.socket &&
			(this.socket.readyState === WebSocket.OPEN || this.socket.readyState === WebSocket.CONNECTING)
		) {
			return;
		}
		if (
			!authState.token ||
			!authState.isAuthenticated ||
			authState.isSessionLocked ||
			authState.isInvalidated
		) {
			return;
		}

		this.manualClose = false;
		this.authFailureHandled = false;
		const wsBase = resolveWsBaseUrl(globalThis.__FLORA_CONFIG__?.wsBaseUrl, API_BASE_URL);
		const url = buildWsUrl(wsBase, authState.token);
		this.socket = new WebSocket(url);

		this.socket.addEventListener('open', () => {
			this.isConnected = true;
			this.reconnectAttempts = 0;
			this.authFailureHandled = false;
			logger.info('websocket', 'Connected');
			if (this.activeChannelId) {
				this.sendSubscribe(this.activeChannelId);
			}
			for (const conversationId of this.dmSubscriptions) {
				this.sendDmSubscribe(conversationId);
			}
			this.runCatchup();
		});

		this.socket.addEventListener('message', (event) => {
			if (typeof event.data !== 'string') return;
			const envelope = parseWsEnvelope(event.data);
			if (!envelope) {
				logger.warn('websocket', 'Ignored invalid websocket envelope');
				return;
			}
			this.onEnvelope(envelope);
		});

		this.socket.addEventListener('close', (event) => {
			this.isConnected = false;
			this.socket = null;
			if (this.manualClose) return;
			if (this.authFailureHandled || isAuthFailureClose(event)) {
				this.handleAuthFailure();
				return;
			}
			this.scheduleReconnect();
		});

		this.socket.addEventListener('error', () => {
			// close event determines retry/failure handling
		});
	}

	disconnect() {
		this.manualClose = true;
		this.clearReconnectTimer();
		this.reconnectAttempts = 0;
		if (this.socket) {
			try {
				this.socket.close();
			} catch {
				// ignore
			}
			this.socket = null;
		}
		this.isConnected = false;
	}

	scheduleReconnect() {
		if (
			this.manualClose ||
			this.authFailureHandled ||
			!authState.isAuthenticated ||
			authState.isSessionLocked ||
			authState.isInvalidated
		) {
			return;
		}
		if (this.reconnectAttempts >= MAX_RECONNECT_ATTEMPTS) {
			logger.warn('websocket', 'Max reconnect attempts reached');
			return;
		}
		const attempt = this.reconnectAttempts++;
		const exp = Math.min(MAX_RECONNECT_MS, BASE_RECONNECT_MS * 2 ** attempt);
		const jitter = Math.floor(Math.random() * 250);
		this.reconnectTimer = setTimeout(() => {
			this.reconnectTimer = null;
			if (!this.manualClose && authState.isAuthenticated && !authState.isSessionLocked) {
				this.connect();
			}
		}, exp + jitter);
	}

	setActiveChannel(channelId: string | null = null) {
		if (this.activeChannelId && this.activeChannelId !== channelId) {
			this.sendUnsubscribe(this.activeChannelId);
		}
		this.activeChannelId = channelId;
		if (!channelId) return;
		this.sendSubscribe(channelId);
		void this.syncMissedMessages(channelId);
	}

	async syncMissedMessages(channelId: string) {
		if (!this.lastKnownMessageId) return;
		try {
			const missed = await ApiClient.request<ApiMessage[]>(
				`/api/v1/channels/${channelId}/messages?after=${encodeURIComponent(this.lastKnownMessageId)}&limit=100`
			);
			for (const message of missed) {
				const mapped = toMessage(message);
				if (mapped.channelId === channelId) {
					messageStore.upsertMessage(mapped);
					this.lastKnownMessageId = mapped.id;
				}
			}
		} catch (error) {
			const detail = error instanceof Error ? error.message : String(error);
			logger.warn('websocket', 'Catch-up sync failed', { detail });
		}
	}

	onEnvelope(envelope: WsEnvelope) {
		const payload = envelope.payload as Record<string, unknown> | undefined;

		switch (envelope.type) {
			case 'Subscribed':
			case 'Unsubscribed':
			case 'Pong':
			case 'MessageSent': {
				const id = payload?.message_id as string | undefined;
				if (id) this.lastKnownMessageId = id;
				return;
			}
			case 'NewMessage':
			case 'MessageUpdated': {
				const message = payload?.message as WsMessagePayload | undefined;
				if (message && typeof message.id === 'string') {
					const mapped = toMessage(message as unknown as ApiMessage);
					messageStore.upsertMessage(mapped);
					this.lastKnownMessageId = mapped.id;
				}
				return;
			}
			case 'MessageDeleted': {
				const message = payload?.message as WsMessagePayload | undefined;
				if (message && typeof message.id === 'string') {
					messageStore.removeMessage(message.id);
					this.lastKnownMessageId = message.id;
				}
				return;
			}
			case 'DmSubscribed':
			case 'DmUnsubscribed': {
				return;
			}
			case 'NewDirectMessage': {
				const message = payload?.message as WsDmMessagePayload | undefined;
				if (!message || typeof message.id !== 'string') return;
				const conversationId =
					(payload?.conversation_id as string | undefined) ?? message.conversation_id;
				if (!conversationId) return;
				for (const listener of this.dmListeners) {
					listener(conversationId, message);
				}
				return;
			}
			case 'DirectMessageUpdated':
			case 'DirectMessageDeleted': {
				const message = payload?.message as WsDmMessagePayload | undefined;
				if (!message || typeof message.id !== 'string') return;
				const conversationId =
					(payload?.conversation_id as string | undefined) ?? message.conversation_id;
				if (!conversationId) return;
				const listeners =
					envelope.type === 'DirectMessageUpdated'
						? this.dmUpdateListeners
						: this.dmDeleteListeners;
				for (const listener of listeners) {
					listener(conversationId, message);
				}
				return;
			}
			case 'PresenceChanged': {
				const userId = payload?.user_id;
				const isOnline = payload?.online;
				if (typeof userId !== 'string' || typeof isOnline !== 'boolean') return;
				for (const listener of this.presenceListeners) {
					listener(userId, isOnline);
				}
				return;
			}
			case 'ResyncRequired': {
				this.runCatchup();
				return;
			}
			case 'Error': {
				if (isAuthFailureEnvelope(envelope)) {
					this.handleAuthFailure();
				}
				return;
			}
			default: {
				return;
			}
		}
	}

	sendSubscribe(channelId: string) {
		if (!channelId || !this.socket || this.socket.readyState !== WebSocket.OPEN) return false;
		this.socket.send(JSON.stringify({ type: 'Subscribe', payload: { channel_id: channelId } }));
		return true;
	}

	sendUnsubscribe(channelId: string) {
		if (!channelId || !this.socket || this.socket.readyState !== WebSocket.OPEN) return false;
		this.socket.send(JSON.stringify({ type: 'Unsubscribe', payload: { channel_id: channelId } }));
		return true;
	}

	subscribeDm(conversationId: string) {
		if (!conversationId) return;
		this.dmSubscriptions.add(conversationId);
		this.sendDmSubscribe(conversationId);
	}

	unsubscribeDm(conversationId: string) {
		if (!conversationId) return;
		this.dmSubscriptions.delete(conversationId);
		this.sendDmUnsubscribe(conversationId);
	}

	onDmMessage(listener: (conversationId: string, message: WsDmMessagePayload) => void) {
		this.dmListeners.add(listener);
		return () => {
			this.dmListeners.delete(listener);
		};
	}

	onDmUpdate(listener: (conversationId: string, message: WsDmMessagePayload) => void) {
		this.dmUpdateListeners.add(listener);
		return () => {
			this.dmUpdateListeners.delete(listener);
		};
	}

	onDmDelete(listener: (conversationId: string, message: WsDmMessagePayload) => void) {
		this.dmDeleteListeners.add(listener);
		return () => {
			this.dmDeleteListeners.delete(listener);
		};
	}

	onDmCatchup(listener: (conversationId: string) => void) {
		this.dmCatchupListeners.add(listener);
		return () => {
			this.dmCatchupListeners.delete(listener);
		};
	}
	onPresence(listener: (userId: string, isOnline: boolean) => void) {
		this.presenceListeners.add(listener);
		return () => {
			this.presenceListeners.delete(listener);
		};
	}

	onMessage(event: { type: string; payload?: unknown }) {
		// Back-compat shim for older callers/tests; prefer onEnvelope with tagged envelopes.
		this.onEnvelope(event as WsEnvelope);
	}
}

export const wsClient = new WsClient();
