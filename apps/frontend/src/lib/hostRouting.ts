/**
 * Host-split da landing (spec 225): o mesmo build serve a landing pública no
 * host da marca e o login direto nos hosts internos de trabalho.
 *
 * - Host público (`flora.mdmv.com.br`): a raiz `/` serve a landing; os CTAs
 *   "Entrar" apontam para o login absoluto interno (a origem de callback OIDC
 *   registrada é qzz.io — um login iniciado no .com.br quebraria o callback).
 * - Hosts internos (`*.mdmv.qzz.io` — produção `flora.` e staging `flora-staging-web.`):
 *   a raiz redireciona para `/login`; qualquer outro pathname passa intacto.
 * - Qualquer outro host (localhost, preview, instalações self-host): comportamento
 *   atual — landing na raiz, login relativo.
 */

export const PUBLIC_LANDING_HOST = 'flora.mdmv.com.br';
export const INTERNAL_LOGIN_URL = 'https://flora.mdmv.qzz.io/login';

const INTERNAL_HOST_SUFFIX = '.mdmv.qzz.io';

function normalize(hostname: string): string {
	// Ponto final de FQDN (`flora.mdmv.qzz.io.`) é forma válida preservada por
	// `URL.hostname` — sem removê-lo os predicados falham em silêncio (ACR 225 r1).
	return hostname.trim().toLowerCase().replace(/\.$/, '');
}

/** Host interno de trabalho: subdomínio de `mdmv.qzz.io` (apex excluído). */
export function isInternalWorkHost(hostname: string): boolean {
	return normalize(hostname).endsWith(INTERNAL_HOST_SUFFIX);
}

/** Destino do CTA "Entrar" para a landing servida neste host. */
export function loginHref(hostname: string): string {
	return normalize(hostname) === PUBLIC_LANDING_HOST ? INTERNAL_LOGIN_URL : '/login';
}

/**
 * Alvo do redirect da raiz neste host, ou `null` quando a raiz deve ser
 * servida normalmente. Só o pathname exatamente `/` redireciona — sem ciclo
 * possível (`/login` nunca é re-encaminhado).
 */
export function rootRedirectTarget(hostname: string, pathname: string): string | null {
	if (pathname !== '/') return null;
	return isInternalWorkHost(hostname) ? '/login' : null;
}
