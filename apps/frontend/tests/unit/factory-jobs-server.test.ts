import { readFileSync } from 'node:fs';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { GET } from '../../src/routes/api/factory-jobs/+server';

const API_URL = 'https://flora.example';
const HUB_URL = 'https://hub.example';
const HUB_TOKEN = 'hub-secret-token';

function okFixtureText(): string {
	return readFileSync(new URL('../fixtures/factory-jobs/ok.json', import.meta.url), 'utf8');
}

function requestWithToken(token?: string): { request: Request } {
	const headers = new Headers();
	if (token) headers.set('Authorization', `Bearer ${token}`);
	return { request: new Request('http://localhost/api/factory-jobs', { headers }) };
}

function jsonResponse(body: unknown, status = 200): Response {
	return Response.json(body, {
		status,
		headers: { 'content-type': 'application/json' }
	});
}

function mockFetch(
	handler: (url: string, init?: RequestInit) => Response | Promise<Response>
): ReturnType<typeof vi.fn> {
	const mock = vi.fn((input: RequestInfo | URL, init?: RequestInit) =>
		handler(String(input), init)
	);
	vi.stubGlobal('fetch', mock);
	return mock;
}

describe('GET /api/factory-jobs', () => {
	beforeEach(() => {
		process.env.FLORA_FACTORY__API_URL = API_URL;
		process.env.FLORA_FACTORY__HUB_URL = HUB_URL;
		process.env.FLORA_FACTORY__HUB_TOKEN = HUB_TOKEN;
		process.env.FLORA_FACTORY__TIMEOUT_MS = '500';
	});

	afterEach(() => {
		vi.unstubAllGlobals();
		delete process.env.FLORA_FACTORY__API_URL;
		delete process.env.FLORA_FACTORY__HUB_URL;
		delete process.env.FLORA_FACTORY__HUB_TOKEN;
		delete process.env.FLORA_FACTORY__TIMEOUT_MS;
	});

	it('rejects missing or malformed bearer with 401 and calls nothing', async () => {
		const fetchMock = mockFetch(() => jsonResponse({}));
		for (const event of [requestWithToken(), requestWithToken('bad token')]) {
			const response = await GET(event);
			expect(response.status).toBe(401);
			expect(await response.json()).toEqual({ error: 'unauthorized' });
		}
		expect(fetchMock).not.toHaveBeenCalled();
	});

	it('fails closed when the hub configuration is absent', async () => {
		delete process.env.FLORA_FACTORY__HUB_TOKEN;
		const fetchMock = mockFetch(() => jsonResponse({}));
		const response = await GET(requestWithToken('user-token'));
		expect(response.status).toBe(503);
		expect(await response.json()).toEqual({ error: 'factory_unavailable' });
		expect(fetchMock).not.toHaveBeenCalled();
	});

	it('maps the session roles/me 401 to 401 without calling the hub', async () => {
		const fetchMock = mockFetch((url) => {
			expect(url).toBe(`${API_URL}/api/v1/roles/me`);
			return jsonResponse({ error: 'unauthorized' }, 401);
		});
		const response = await GET(requestWithToken('user-token'));
		expect(response.status).toBe(401);
		expect(fetchMock).toHaveBeenCalledTimes(1);
	});

	it('denies a session without factory:read or wildcard with 403', async () => {
		mockFetch((url) => {
			if (url.endsWith('/api/v1/roles/me')) {
				return jsonResponse({
					role_id: 'r1',
					role_name: 'Member',
					permissions: ['org:read', 'org:admin']
				});
			}
			throw new Error('hub must not be called');
		});
		const response = await GET(requestWithToken('user-token'));
		expect(response.status).toBe(403);
		expect(await response.json()).toEqual({ error: 'forbidden' });
	});

	it('accepts factory:read, legacy FactoryRead and wildcard sessions', async () => {
		for (const permissions of [['factory:read'], ['FactoryRead'], ['*']]) {
			const response = await (async () => {
				mockFetch((url) =>
					jsonResponse(
						url.endsWith('/api/v1/roles/me')
							? { role_id: 'r1', role_name: 'Admin', permissions }
							: (JSON.parse(okFixtureText()) as unknown)
					)
				);
				return GET(requestWithToken('user-token'));
			})();
			expect(response.status).toBe(200);
			vi.unstubAllGlobals();
		}
	});

	it('proxies a sanitized envelope and never returns secrets or unknown fields', async () => {
		const fetchMock = mockFetch((url, init) => {
			if (url === `${API_URL}/api/v1/roles/me`) {
				expect(new Headers(init?.headers).get('Authorization')).toBe('Bearer user-token');
				return jsonResponse({ role_id: 'r1', role_name: 'Admin', permissions: ['factory:read'] });
			}
			expect(url).toBe(`${HUB_URL}/factory/jobs`);
			expect(new Headers(init?.headers).get('Authorization')).toBe(`Bearer ${HUB_TOKEN}`);
			return jsonResponse(JSON.parse(okFixtureText()) as unknown);
		});

		const response = await GET(requestWithToken('user-token'));
		expect(response.status).toBe(200);
		expect(response.headers.get('cache-control')).toBe('no-store');
		const text = await response.text();
		expect(text).not.toContain(HUB_TOKEN);
		expect(text).not.toContain('secret-token-should-not-leak');
		expect(text).not.toContain('private note must not leak');
		const body = JSON.parse(text) as { schema: string; items: Array<{ id: string }> };
		expect(body.schema).toBe('factory-jobs/1');
		expect(body.items).toHaveLength(5);
		expect(fetchMock).toHaveBeenCalledTimes(2);
	});

	it('maps a roles/me outage to 503 and a timeout to 504', async () => {
		mockFetch(() => Promise.reject(new Error('boom')));
		const outage = await GET(requestWithToken('user-token'));
		expect(outage.status).toBe(503);
		expect(await outage.json()).toEqual({ error: 'factory_unavailable' });

		vi.unstubAllGlobals();
		process.env.FLORA_FACTORY__TIMEOUT_MS = '10';
		mockFetch((url, init) => {
			if (url.endsWith('/api/v1/roles/me')) {
				return jsonResponse({ permissions: ['factory:read'] });
			}
			return new Promise((_resolve, reject) => {
				init?.signal?.addEventListener('abort', () =>
					reject(new DOMException('Aborted', 'AbortError'))
				);
			});
		});
		const timeout = await GET(requestWithToken('user-token'));
		expect(timeout.status).toBe(504);
		expect(await timeout.json()).toEqual({ error: 'factory_timeout' });
	});

	it('returns 503 without calling upstream when the client request is already aborted', async () => {
		const fetchMock = mockFetch(() => jsonResponse({}));
		const controller = new AbortController();
		controller.abort();
		const headers = new Headers({ Authorization: 'Bearer user-token' });
		const response = await GET({
			request: new Request('http://localhost/api/factory-jobs', {
				headers,
				signal: controller.signal
			})
		});
		expect(response.status).toBe(503);
		expect(fetchMock).not.toHaveBeenCalled();
	});

	it('times out while reading a slow upstream body', async () => {
		process.env.FLORA_FACTORY__TIMEOUT_MS = '10';
		mockFetch((url) => {
			if (url.endsWith('/api/v1/roles/me')) return jsonResponse({ permissions: ['factory:read'] });
			const slow = { ok: true, status: 200, text: () => new Promise<string>(() => {}) };
			return slow as unknown as Response;
		});
		const response = await GET(requestWithToken('user-token'));
		expect(response.status).toBe(504);
		expect(await response.json()).toEqual({ error: 'factory_timeout' });
	});

	it('maps hub errors and invalid payloads without echoing upstream bodies', async () => {
		mockFetch((url) => {
			return url.endsWith('/api/v1/roles/me')
				? jsonResponse({ permissions: ['factory:read'] })
				: new Response('upstream secret detail', { status: 500 });
		});
		const failed = await GET(requestWithToken('user-token'));
		expect(failed.status).toBe(503);
		expect(await failed.text()).not.toContain('upstream secret detail');

		vi.unstubAllGlobals();
		mockFetch((url) => {
			return url.endsWith('/api/v1/roles/me')
				? jsonResponse({ permissions: ['factory:read'] })
				: new Response('not-json', { status: 200 });
		});
		const badJson = await GET(requestWithToken('user-token'));
		expect(badJson.status).toBe(502);
		expect(await badJson.json()).toEqual({ error: 'factory_invalid_response' });

		vi.unstubAllGlobals();
		mockFetch((url) =>
			jsonResponse(
				url.endsWith('/api/v1/roles/me')
					? { permissions: ['factory:read'] }
					: { schema: 'factory-jobs/2', generated_at: 'x', queues: {}, items: [] }
			)
		);
		const badSchema = await GET(requestWithToken('user-token'));
		expect(badSchema.status).toBe(502);
		expect(await badSchema.json()).toEqual({ error: 'factory_invalid_response' });
	});
});
