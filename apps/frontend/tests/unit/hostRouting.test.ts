import { describe, expect, it } from 'vitest';

import {
	INTERNAL_LOGIN_URL,
	isInternalWorkHost,
	loginHref,
	rootRedirectTarget
} from '../../src/lib/hostRouting';

describe('isInternalWorkHost', () => {
	it('accepts the production and staging work subdomains', () => {
		expect(isInternalWorkHost('flora.mdmv.qzz.io')).toBe(true);
		expect(isInternalWorkHost('flora-staging-web.mdmv.qzz.io')).toBe(true);
	});

	it('rejects the public host, the apex, localhost and lookalikes', () => {
		expect(isInternalWorkHost('flora.mdmv.com.br')).toBe(false);
		expect(isInternalWorkHost('mdmv.qzz.io')).toBe(false);
		expect(isInternalWorkHost('localhost')).toBe(false);
		expect(isInternalWorkHost('evil-mdmv.qzz.io')).toBe(false);
		expect(isInternalWorkHost('flora.mdmv.qzz.io.evil.example')).toBe(false);
	});

	it('normalizes case and surrounding whitespace', () => {
		expect(isInternalWorkHost(' Flora.MDMV.QZZ.IO ')).toBe(true);
	});

	it('accepts the trailing-dot FQDN form', () => {
		expect(isInternalWorkHost('flora.mdmv.qzz.io.')).toBe(true);
		expect(rootRedirectTarget('flora.mdmv.qzz.io.', '/')).toBe('/login');
		expect(loginHref('flora.mdmv.com.br.')).toBe(INTERNAL_LOGIN_URL);
	});
});

describe('rootRedirectTarget', () => {
	it('redirects only the root path on internal hosts', () => {
		expect(rootRedirectTarget('flora.mdmv.qzz.io', '/')).toBe('/login');
		expect(rootRedirectTarget('flora-staging-web.mdmv.qzz.io', '/')).toBe('/login');
	});

	it('never redirects on the public host or localhost', () => {
		expect(rootRedirectTarget('flora.mdmv.com.br', '/')).toBeNull();
		expect(rootRedirectTarget('localhost', '/')).toBeNull();
	});

	it('never redirects non-root paths, so no redirect loop is possible', () => {
		expect(rootRedirectTarget('flora.mdmv.qzz.io', '/login')).toBeNull();
		expect(rootRedirectTarget('flora.mdmv.qzz.io', '/callback')).toBeNull();
		expect(rootRedirectTarget('flora.mdmv.qzz.io', '/app')).toBeNull();
	});
});

describe('loginHref', () => {
	it('points at the absolute internal login from the public landing', () => {
		expect(loginHref('flora.mdmv.com.br')).toBe(INTERNAL_LOGIN_URL);
		expect(loginHref('Flora.MDMV.com.br')).toBe(INTERNAL_LOGIN_URL);
	});

	it('keeps the relative login on staging, localhost and internal hosts', () => {
		expect(loginHref('flora-staging-web.mdmv.qzz.io')).toBe('/login');
		expect(loginHref('localhost')).toBe('/login');
		expect(loginHref('flora.mdmv.qzz.io')).toBe('/login');
	});
});
