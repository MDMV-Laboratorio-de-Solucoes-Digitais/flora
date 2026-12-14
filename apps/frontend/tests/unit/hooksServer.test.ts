import { describe, expect, it, vi } from 'vitest';

import { handle } from '../../src/hooks.server';

/**
 * O `handle` do servidor (spec 225) com event/resolve simulados: só
 * GET/HEAD na raiz de host interno redireciona (302 + Location); todo o
 * restante passa intacto para o `resolve`.
 */
function callHook(method: string, url: string) {
	const resolve = vi.fn(async () => new Response('ok', { status: 200 }));
	const event = {
		request: new Request('https://placeholder.invalid/', { method }),
		url: new URL(url)
	};
	// Request/url reais bastam para o contrato usado pelo hook; o restante
	// do RequestEvent não é tocado pelo código sob teste.
	return { resolve, promise: handle({ event, resolve } as never) };
}

describe('hooks.server handle (spec 225)', () => {
	it('redirects GET / on the internal production host to /login', async () => {
		const { resolve, promise } = callHook('GET', 'https://flora.mdmv.qzz.io/');
		const response = await promise;
		expect(response.status).toBe(302);
		expect(response.headers.get('location')).toBe('/login');
		expect(resolve).not.toHaveBeenCalled();
	});

	it('redirects HEAD / on the internal staging web host', async () => {
		const { promise } = callHook('HEAD', 'https://flora-staging-web.mdmv.qzz.io/');
		const response = await promise;
		expect(response.status).toBe(302);
		expect(response.headers.get('location')).toBe('/login');
	});

	it('redirects the trailing-dot FQDN form of the internal host', async () => {
		const { promise } = callHook('GET', 'https://flora.mdmv.qzz.io./');
		const response = await promise;
		expect(response.status).toBe(302);
	});

	it('serves the landing untouched on the public host and localhost', async () => {
		for (const url of ['https://flora.mdmv.com.br/', 'https://localhost:4173/']) {
			const { resolve, promise } = callHook('GET', url);
			const response = await promise;
			expect(response.status).toBe(200);
			expect(resolve).toHaveBeenCalledOnce();
		}
	});

	it('passes /login and /callback through on the internal host', async () => {
		for (const path of ['/login', '/callback']) {
			const { resolve, promise } = callHook('GET', `https://flora.mdmv.qzz.io${path}`);
			const response = await promise;
			expect(response.status).toBe(200);
			expect(resolve).toHaveBeenCalledOnce();
		}
	});

	it('passes non-GET/HEAD methods through even at the internal root', async () => {
		const { resolve, promise } = callHook('POST', 'https://flora.mdmv.qzz.io/');
		const response = await promise;
		expect(response.status).toBe(200);
		expect(resolve).toHaveBeenCalledOnce();
	});
});
