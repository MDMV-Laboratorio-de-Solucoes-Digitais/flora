import type { Handle } from '@sveltejs/kit/hooks';

import { rootRedirectTarget } from '$lib/hostRouting';

/**
 * Spec 225: nos hosts internos de trabalho (`*.mdmv.qzz.io`) a raiz não serve
 * a landing pública — redireciona para o login. 302 temporário (transição de
 * domínio reversível; vira 301 só com decisão própria). Todo o restante do
 * request segue para o resolve normalmente (`/login`, `/callback`, `(app)`).
 */
export const handle: Handle = async ({ event, resolve }) => {
	if (event.request.method === 'GET') {
		const target = rootRedirectTarget(event.url.hostname, event.url.pathname);
		if (target !== null) {
			return new Response(null, {
				status: 302,
				headers: { location: target }
			});
		}
	}
	return resolve(event);
};
