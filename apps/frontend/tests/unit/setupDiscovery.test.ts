import { describe, expect, it } from 'vitest';
import { t } from '$lib/i18n';
import {
	SETUP_CHECK_IDS,
	SETUP_CHECK_STATUSES,
	checkHintKey,
	checkStatusDetailKey,
	checkStatusLabelKey,
	checkTitleKey,
	environmentSnippet,
	fetchSetupDiscovery,
	isSetupAvailable,
	isValidSetupEmail,
	parseSetupDiscovery,
	suggestedOrganizationName,
	summarizeDiscovery,
	type SetupDiscovery
} from '../../src/lib/setup/discovery';

function fixture(): SetupDiscovery {
	return {
		detected: {
			request_origin: 'https://flora.example.test',
			request_host: 'flora.example.test',
			cross_origin: true,
			host_kind: 'domain',
			suggested_organization_name: 'Flora'
		},
		checks: [
			{
				id: 'public_url',
				status: 'needs_attention',
				current: 'http://localhost:3000',
				suggested: 'https://flora.example.test'
			},
			{
				id: 'cors_origin',
				status: 'needs_attention',
				current: null,
				suggested: 'https://flora.example.test'
			},
			{ id: 'local_password_login', status: 'ok', current: 'enabled', suggested: null },
			{ id: 'oidc', status: 'optional', current: null, suggested: null },
			{ id: 'database', status: 'ok', current: null, suggested: null },
			{ id: 'storage', status: 'ok', current: 'local', suggested: null },
			{ id: 'search', status: 'optional', current: 'postgres', suggested: null },
			{ id: 'realtime', status: 'optional', current: 'in_process', suggested: null },
			{ id: 'hitl', status: 'optional', current: null, suggested: null },
			{ id: 'email', status: 'unavailable', current: null, suggested: null }
		]
	};
}

describe('setup discovery contract', () => {
	it('parses the allowlisted discovery payload and rejects malformed shapes', () => {
		const parsed = parseSetupDiscovery(fixture());
		expect(parsed).toEqual(fixture());
		expect(parseSetupDiscovery(null)).toBeNull();
		expect(parseSetupDiscovery({})).toBeNull();
		expect(
			parseSetupDiscovery({ ...fixture(), detected: { ...fixture().detected, host_kind: 'other' } })
		).toBeNull();
		expect(parseSetupDiscovery({ ...fixture(), checks: 'nope' })).toBeNull();
		const badStatus = fixture();
		badStatus.checks[0] = { ...badStatus.checks[0], status: 'warning' as never };
		expect(parseSetupDiscovery(badStatus)).toBeNull();
		const badId = fixture();
		badId.checks[0] = { ...badId.checks[0], id: 'unknown' as never };
		expect(parseSetupDiscovery(badId)).toBeNull();
		const badCurrent = fixture();
		badCurrent.checks[0] = { ...badCurrent.checks[0], current: 42 as never };
		expect(parseSetupDiscovery(badCurrent)).toBeNull();
	});

	it('maps every check/status to existing pt-BR translation keys', () => {
		for (const id of SETUP_CHECK_IDS) {
			expect(t[checkTitleKey(id)]).toBeTruthy();
			const hintKey = checkHintKey(id);
			expect(hintKey === null || t[hintKey].length > 0).toBe(true);
		}
		for (const status of SETUP_CHECK_STATUSES) {
			expect(t[checkStatusLabelKey(status)]).toBeTruthy();
			expect(t[checkStatusDetailKey(status)]).toBeTruthy();
		}
	});

	it('summarizes statuses and suggests a capped organization name', () => {
		expect(summarizeDiscovery(fixture())).toEqual({
			ok: 3,
			needsAttention: 2,
			optional: 4,
			unavailable: 1
		});
		expect(suggestedOrganizationName(fixture())).toBe('Flora');
		expect(
			suggestedOrganizationName({
				...fixture(),
				detected: { ...fixture().detected, suggested_organization_name: '  Equipe Exemplo  ' }
			})
		).toBe('Equipe Exemplo');
		expect(
			suggestedOrganizationName({
				...fixture(),
				detected: { ...fixture().detected, suggested_organization_name: ' '.repeat(3) }
			})
		).toBe('Flora');
		expect(suggestedOrganizationName(null)).toBe('Flora');
	});

	it('builds copyable environment snippets only for attention checks with suggestions', () => {
		const data = fixture();
		expect(environmentSnippet(data.checks[0])).toBe(
			'FLORA_APP__BASE_URL=https://flora.example.test'
		);
		expect(environmentSnippet(data.checks[1])).toBe(
			'FLORA_APP__CORS_ORIGINS=["https://flora.example.test"]'
		);
		expect(environmentSnippet(data.checks[2])).toBeNull();
		expect(environmentSnippet({ ...data.checks[0], suggested: null })).toBeNull();
		expect(environmentSnippet({ ...data.checks[0], status: 'ok' })).toBeNull();
	});

	it('validates admin e-mails mirroring the backend rules', () => {
		expect(isValidSetupEmail('Admin@Exemplo.com')).toBe(true);
		expect(isValidSetupEmail('admin@exemplo.com.br')).toBe(true);
		expect(isValidSetupEmail(' admin@exemplo.com ')).toBe(true);
		expect(isValidSetupEmail('')).toBe(false);
		expect(isValidSetupEmail('sem-arroba')).toBe(false);
		expect(isValidSetupEmail('admin@localhost')).toBe(false);
		expect(isValidSetupEmail('admin@exemplo..com')).toBe(false);
		expect(isValidSetupEmail('.admin@exemplo.com')).toBe(false);
		expect(isValidSetupEmail('a b@exemplo.com')).toBe(false);
		expect(isValidSetupEmail('admin@exemplo.com@extra')).toBe(false);
		expect(isValidSetupEmail(`${'a'.repeat(250)}@exemplo.com`)).toBe(false);
	});
});

const okFetch: typeof fetch = async () => Response.json(fixture());
const goneFetch: typeof fetch = async () =>
	Response.json({ error: 'setup_completed' }, { status: 410 });
const serverErrorFetch: typeof fetch = async () =>
	Response.json({ error: 'internal' }, { status: 500 });
const invalidBodyFetch: typeof fetch = async () => Response.json({ hello: 'world' });
const offlineFetch: typeof fetch = async () => {
	throw new Error('offline');
};
const availableFetch: typeof fetch = async () => Response.json({ available: true });
const unavailableFetch: typeof fetch = async () => Response.json({ available: false });
const unavailableStatusFetch: typeof fetch = async () => Response.json({}, { status: 503 });

describe('setup discovery fetch helpers', () => {
	it('returns ok for a valid payload, configured for 410 and error otherwise', async () => {
		expect(await fetchSetupDiscovery('http://api.test', okFetch)).toEqual({
			kind: 'ok',
			discovery: fixture()
		});
		expect(await fetchSetupDiscovery('http://api.test', goneFetch)).toEqual({
			kind: 'configured'
		});
		expect(await fetchSetupDiscovery('http://api.test', serverErrorFetch)).toEqual({
			kind: 'error'
		});
		expect(await fetchSetupDiscovery('http://api.test', invalidBodyFetch)).toEqual({
			kind: 'error'
		});
		expect(await fetchSetupDiscovery('http://api.test', offlineFetch)).toEqual({ kind: 'error' });
	});

	it('reads bootstrap availability fail-closed', async () => {
		expect(await isSetupAvailable('http://api.test', availableFetch)).toBe(true);
		expect(await isSetupAvailable('http://api.test', unavailableFetch)).toBe(false);
		expect(await isSetupAvailable('http://api.test', unavailableStatusFetch)).toBe(false);
		expect(await isSetupAvailable('http://api.test', offlineFetch)).toBe(false);
	});
});
