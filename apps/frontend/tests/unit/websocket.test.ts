import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

class FakeWebSocket {
	static OPEN = 1;
	static CONNECTING = 0;
	static CLOSED = 3;
	private listeners: Record<string, Array<(event_: unknown) => void>> = {};
	readyState = FakeWebSocket.CONNECTING;
	url: string;
	sent: string[] = [];

	constructor(url: string) {
		this.url = url;
		(sockets as FakeWebSocket[]).push(this);
	}

	addEventListener(type: string, callback: (event_: unknown) => void) {
		this.listeners[type] ??= [];
		this.listeners[type].push(callback);
	}

	send(data: string) {
		this.sent.push(data);
	}

	close(code?: number, reason?: string) {
		this.readyState = FakeWebSocket.CLOSED;
		this.emit('close', { code: code ?? 1000, reason: reason ?? '' });
	}

	emit(type: string, event_: unknown) {
		const callbacks = this.listeners[type] ?? [];
		for (const callback of callbacks) callback(event_);
	}

	open() {
		this.readyState = FakeWebSocket.OPEN;
		this.emit('open', {});
	}
}

let sockets: FakeWebSocket[] = [];

const requestMock = vi.fn();

vi.mock('$lib/api/client', () => ({
	API_BASE_URL: 'http://localhost:3000',
	ApiClient: { request: requestMock },
	resolveWsBaseUrl: (ws: string | null | undefined, api: string) =>
		typeof ws === 'string' && ws.trim().length > 0 ? ws.trim() : api
}));

vi.mock('$lib/state/MessageStore.svelte', () => ({
	messageStore: { addMessage: vi.fn(), upsertMessage: vi.fn(), removeMessage: vi.fn() }
}));

const authStateMock = {
	token: 'tok-1',
	isAuthenticated: true,
	isSessionLocked: false,
	isInvalidated: false,
	lockSession: vi.fn(),
	invalidate: vi.fn()
};

vi.mock('$lib/state/AuthState.svelte', () => ({
	authState: authStateMock
}));

describe('WsClient', () => {
	beforeEach(() => {
		sockets = [];
		vi.useFakeTimers();
		authStateMock.token = 'tok-1';
		authStateMock.isAuthenticated = true;
		authStateMock.isSessionLocked = false;
		authStateMock.isInvalidated = false;
		authStateMock.lockSession.mockReset();
		authStateMock.invalidate.mockReset();
		vi.stubGlobal('WebSocket', FakeWebSocket as unknown as typeof WebSocket);
	});

	afterEach(() => {
		vi.useRealTimers();
		vi.unstubAllGlobals();
	});

	it('builds /api/v1/ws url with ws scheme and token', async () => {
		const { WsClient, buildWsUrl } = await import('../../src/lib/api/websocket');
		expect(buildWsUrl('http://localhost:3000', 'abc')).toBe(
			'ws://localhost:3000/api/v1/ws?token=abc'
		);
		const client = new WsClient();
		client.connect();
		expect(sockets[0]?.url).toBe('ws://localhost:3000/api/v1/ws?token=tok-1');
	});

	it('parses tagged envelopes safely and ignores unknown/invalid', async () => {
		const { parseWsEnvelope, WsClient } = await import('../../src/lib/api/websocket');
		expect(parseWsEnvelope('not json')).toBeNull();
		expect(parseWsEnvelope(JSON.stringify({ nope: true }))).toBeNull();
		expect(parseWsEnvelope(JSON.stringify({ type: 'Pong', payload: {} }))?.type).toBe('Pong');
		const client = new WsClient();
		expect(() => client.onEnvelope({ type: 'Unknown', payload: { x: 1 } })).not.toThrow();
	});

	it('stops reconnect and locks session on auth/policy close', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		client.connect();
		sockets[0].open();
		sockets[0].close(1008, 'Unauthorized');
		await vi.runAllTimersAsync();
		expect(authStateMock.lockSession).toHaveBeenCalledTimes(1);
		expect(sockets).toHaveLength(1);
		expect(client.reconnectTimer).toBeNull();
	});

	it('uses bounded backoff reconnect for retryable close', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		client.connect();
		sockets[0].open();
		sockets[0].close(1006, '');
		expect(sockets).toHaveLength(1);
		await vi.advanceTimersByTimeAsync(20_000);
		expect(sockets.length).toBeGreaterThan(1);
	});

	it('sends SubscribeDm while open and resubscribes on reconnect', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		client.connect();
		sockets[0].open();
		client.subscribeDm('conv-1');
		const subscribeEnvelope = JSON.stringify({
			type: 'SubscribeDm',
			payload: { conversation_id: 'conv-1' }
		});
		expect(sockets[0].sent).toContain(subscribeEnvelope);

		sockets[0].close(1006, '');
		await vi.advanceTimersByTimeAsync(20_000);
		expect(sockets).toHaveLength(2);
		sockets[1].open();
		expect(sockets[1].sent).toContain(subscribeEnvelope);
	});

	it('delivers NewDirectMessage to listeners without touching channel message state', async () => {
		const { messageStore } = await import('$lib/state/MessageStore.svelte');
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		const listener = vi.fn();
		client.onDmMessage(listener);
		const message = {
			id: 'dm-1',
			conversation_id: 'conv-1',
			sender_id: 'user-2',
			sender_name: 'Bob',
			sender_avatar_url: null,
			content: 'oi',
			created_at: '2026-01-01T00:00:00Z',
			updated_at: '2026-01-01T00:00:00Z'
		};

		client.onEnvelope({
			type: 'NewDirectMessage',
			payload: { conversation_id: 'conv-1', message }
		});

		expect(listener).toHaveBeenCalledTimes(1);
		expect(listener).toHaveBeenCalledWith('conv-1', message);
		expect(messageStore.upsertMessage).not.toHaveBeenCalled();
		expect(client.lastKnownMessageId).toBeNull();
	});

	it('stops DM delivery after the onDmMessage cleanup runs', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		const listener = vi.fn();
		const cleanup = client.onDmMessage(listener);
		cleanup();

		client.onEnvelope({
			type: 'NewDirectMessage',
			payload: {
				conversation_id: 'conv-1',
				message: {
					id: 'dm-1',
					conversation_id: 'conv-1',
					sender_id: 'user-2',
					sender_name: 'Bob',
					sender_avatar_url: null,
					content: 'oi',
					created_at: '2026-01-01T00:00:00Z',
					updated_at: '2026-01-01T00:00:00Z'
				}
			}
		});

		expect(listener).not.toHaveBeenCalled();
	});

	it('delivers DirectMessageUpdated/Deleted to listeners without touching channel message state', async () => {
		const { messageStore } = await import('$lib/state/MessageStore.svelte');
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		const onUpdate = vi.fn();
		const onDelete = vi.fn();
		client.onDmUpdate(onUpdate);
		client.onDmDelete(onDelete);
		const message = {
			id: 'dm-1',
			conversation_id: 'conv-1',
			sender_id: 'user-2',
			sender_name: 'Bob',
			sender_avatar_url: null,
			content: 'editado',
			created_at: '2026-01-01T00:00:00Z',
			updated_at: '2026-01-01T01:00:00Z'
		};

		client.onEnvelope({
			type: 'DirectMessageUpdated',
			payload: { conversation_id: 'conv-1', message }
		});
		client.onEnvelope({
			type: 'DirectMessageDeleted',
			payload: { conversation_id: 'conv-1', message }
		});

		expect(onUpdate).toHaveBeenCalledWith('conv-1', message);
		expect(onDelete).toHaveBeenCalledWith('conv-1', message);
		expect(messageStore.upsertMessage).not.toHaveBeenCalled();
		expect(messageStore.removeMessage).not.toHaveBeenCalled();
		expect(client.lastKnownMessageId).toBeNull();
	});

	it('stops update/delete delivery after their cleanups run', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		const onUpdate = vi.fn();
		const onDelete = vi.fn();
		const stopUpdate = client.onDmUpdate(onUpdate);
		const stopDelete = client.onDmDelete(onDelete);
		stopUpdate();
		stopDelete();
		const message = {
			id: 'dm-1',
			conversation_id: 'conv-1',
			sender_id: 'user-2',
			sender_name: 'Bob',
			sender_avatar_url: null,
			content: 'editado',
			created_at: '2026-01-01T00:00:00Z',
			updated_at: '2026-01-01T01:00:00Z'
		};

		client.onEnvelope({
			type: 'DirectMessageUpdated',
			payload: { conversation_id: 'conv-1', message }
		});
		client.onEnvelope({
			type: 'DirectMessageDeleted',
			payload: { conversation_id: 'conv-1', message }
		});

		expect(onUpdate).not.toHaveBeenCalled();
		expect(onDelete).not.toHaveBeenCalled();
	});

	it('notifies dm catchup listeners with each subscribed conversation on open', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		const listener = vi.fn();
		client.onDmCatchup(listener);
		client.connect();
		client.subscribeDm('conv-1');
		client.subscribeDm('conv-2');
		sockets[0].open();

		expect(listener.mock.calls).toEqual([['conv-1'], ['conv-2']]);
	});

	it('runs dm catchup listeners again when ResyncRequired arrives mid-session', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		const listener = vi.fn();
		client.onDmCatchup(listener);
		client.connect();
		client.subscribeDm('conv-1');
		client.subscribeDm('conv-2');
		sockets[0].open();
		expect(listener.mock.calls).toEqual([['conv-1'], ['conv-2']]);

		listener.mockClear();
		client.onEnvelope({ type: 'ResyncRequired', payload: { skipped: 7 } });
		expect(listener.mock.calls).toEqual([['conv-1'], ['conv-2']]);

		// Missing payload must not break the handler.
		listener.mockClear();
		client.onEnvelope({ type: 'ResyncRequired' });
		expect(listener.mock.calls).toEqual([['conv-1'], ['conv-2']]);
	});

	it('syncs the active channel from the last known cursor on ResyncRequired', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		requestMock.mockReset();
		requestMock.mockResolvedValue([]);
		client.connect();
		sockets[0].open();
		client.lastKnownMessageId = 'm-1';
		client.setActiveChannel('chan-1');
		// setActiveChannel already syncs once; clear and prove ResyncRequired re-runs it.
		requestMock.mockClear();

		client.onEnvelope({ type: 'ResyncRequired', payload: { skipped: 3 } });

		expect(requestMock).toHaveBeenCalledWith(
			expect.stringContaining('/api/v1/channels/chan-1/messages?after=m-1')
		);
	});

	it('stops dm catchup delivery after cleanup and on later opens', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		const listener = vi.fn();
		const cleanup = client.onDmCatchup(listener);
		client.connect();
		client.subscribeDm('conv-1');
		sockets[0].open();
		expect(listener).toHaveBeenCalledTimes(1);

		cleanup();
		sockets[0].close(1006, '');
		await vi.advanceTimersByTimeAsync(20_000);
		sockets[1].open();
		expect(listener).toHaveBeenCalledTimes(1);
	});

	it('delivers PresenceChanged to presence listeners without touching channel message state', async () => {
		const { messageStore } = await import('$lib/state/MessageStore.svelte');
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		const listener = vi.fn();
		client.onPresence(listener);

		client.onEnvelope({ type: 'PresenceChanged', payload: { user_id: 'user-2', online: true } });

		expect(listener).toHaveBeenCalledTimes(1);
		expect(listener).toHaveBeenCalledWith('user-2', true);
		expect(messageStore.upsertMessage).not.toHaveBeenCalled();
		expect(messageStore.removeMessage).not.toHaveBeenCalled();
		expect(client.lastKnownMessageId).toBeNull();
	});

	it('stops presence delivery after the onPresence cleanup runs', async () => {
		const { WsClient } = await import('../../src/lib/api/websocket');
		const client = new WsClient();
		const listener = vi.fn();
		const cleanup = client.onPresence(listener);
		cleanup();

		client.onEnvelope({ type: 'PresenceChanged', payload: { user_id: 'user-2', online: false } });

		expect(listener).not.toHaveBeenCalled();
	});

	it('listDmMessages appends the after query param and keeps limit', async () => {
		requestMock.mockReset();
		requestMock.mockResolvedValue({ messages: [] });
		const { listDmMessages } = await import('../../src/lib/api/dms');

		await listDmMessages('conv-1', 'dm-9');
		expect(requestMock).toHaveBeenCalledWith('/api/v1/dms/conv-1/messages?limit=50&after=dm-9');

		await listDmMessages('conv-1');
		expect(requestMock).toHaveBeenLastCalledWith('/api/v1/dms/conv-1/messages?limit=50');
	});
});
