import type { TranslationKey } from '$lib/i18n';

/** Stable check identifiers returned by `GET /api/v1/bootstrap/discovery`. */
export const SETUP_CHECK_IDS = [
	'public_url',
	'cors_origin',
	'local_password_login',
	'oidc',
	'database',
	'storage',
	'search',
	'realtime',
	'hitl',
	'email'
] as const;

export type SetupCheckId = (typeof SETUP_CHECK_IDS)[number];

/** Status values of the discovery contract. */
export const SETUP_CHECK_STATUSES = ['ok', 'needs_attention', 'optional', 'unavailable'] as const;

export type SetupCheckStatus = (typeof SETUP_CHECK_STATUSES)[number];

export const SETUP_HOST_KINDS = ['local', 'ip', 'domain'] as const;

export type SetupHostKind = (typeof SETUP_HOST_KINDS)[number];

export type SetupCheck = {
	id: SetupCheckId;
	status: SetupCheckStatus;
	current: string | null;
	suggested: string | null;
};

export type SetupDetected = {
	request_origin: string | null;
	request_host: string | null;
	cross_origin: boolean;
	host_kind: SetupHostKind;
	suggested_organization_name: string;
};

export type SetupDiscovery = {
	detected: SetupDetected;
	checks: SetupCheck[];
};

export type SetupDiscoveryResult =
	{ kind: 'ok'; discovery: SetupDiscovery } | { kind: 'configured' } | { kind: 'error' };

export type SetupSummary = {
	ok: number;
	needsAttention: number;
	optional: number;
	unavailable: number;
};

const CHECK_TITLE_KEYS: Record<SetupCheckId, TranslationKey> = {
	public_url: 'setup.check.publicUrl.title',
	cors_origin: 'setup.check.corsOrigin.title',
	local_password_login: 'setup.check.localPassword.title',
	oidc: 'setup.check.oidc.title',
	database: 'setup.check.database.title',
	storage: 'setup.check.storage.title',
	search: 'setup.check.search.title',
	realtime: 'setup.check.realtime.title',
	hitl: 'setup.check.hitl.title',
	email: 'setup.check.email.title'
};

const CHECK_HINT_KEYS: Partial<Record<SetupCheckId, TranslationKey>> = {
	public_url: 'setup.check.publicUrl.hint',
	cors_origin: 'setup.check.corsOrigin.hint',
	local_password_login: 'setup.check.localPassword.hint',
	oidc: 'setup.check.oidc.hint',
	database: 'setup.check.database.hint',
	storage: 'setup.check.storage.hint',
	search: 'setup.check.search.hint',
	realtime: 'setup.check.realtime.hint',
	hitl: 'setup.check.hitl.hint',
	email: 'setup.check.email.hint'
};

const STATUS_LABEL_KEYS: Record<SetupCheckStatus, TranslationKey> = {
	ok: 'setup.status.ok',
	needs_attention: 'setup.status.needsAttention',
	optional: 'setup.status.optional',
	unavailable: 'setup.status.unavailable'
};

const STATUS_DETAIL_KEYS: Record<SetupCheckStatus, TranslationKey> = {
	ok: 'setup.detail.ok',
	needs_attention: 'setup.detail.needsAttention',
	optional: 'setup.detail.optional',
	unavailable: 'setup.detail.unavailable'
};

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null;
}

function isSetupCheckId(value: unknown): value is SetupCheckId {
	return typeof value === 'string' && (SETUP_CHECK_IDS as readonly string[]).includes(value);
}

function isSetupCheckStatus(value: unknown): value is SetupCheckStatus {
	return typeof value === 'string' && (SETUP_CHECK_STATUSES as readonly string[]).includes(value);
}

function isNullableString(value: unknown): value is string | null {
	return value === null || typeof value === 'string';
}

function isHostKind(value: unknown): value is SetupHostKind {
	return typeof value === 'string' && (SETUP_HOST_KINDS as readonly string[]).includes(value);
}

/** Validates untrusted discovery JSON against the fixed contract allowlist. */
export function parseSetupDiscovery(data: unknown): SetupDiscovery | null {
	if (!isRecord(data) || !isRecord(data.detected) || !Array.isArray(data.checks)) return null;
	const detected = data.detected;
	if (
		!isNullableString(detected.request_origin) ||
		!isNullableString(detected.request_host) ||
		typeof detected.cross_origin !== 'boolean' ||
		!isHostKind(detected.host_kind) ||
		typeof detected.suggested_organization_name !== 'string'
	) {
		return null;
	}
	const checks: SetupCheck[] = [];
	for (const entry of data.checks) {
		if (
			!isRecord(entry) ||
			!isSetupCheckId(entry.id) ||
			!isSetupCheckStatus(entry.status) ||
			!isNullableString(entry.current) ||
			!isNullableString(entry.suggested)
		) {
			return null;
		}
		checks.push({
			id: entry.id,
			status: entry.status,
			current: entry.current,
			suggested: entry.suggested
		});
	}
	return {
		detected: {
			request_origin: detected.request_origin,
			request_host: detected.request_host,
			cross_origin: detected.cross_origin,
			host_kind: detected.host_kind,
			suggested_organization_name: detected.suggested_organization_name
		},
		checks
	};
}

export function checkTitleKey(id: SetupCheckId): TranslationKey {
	return CHECK_TITLE_KEYS[id];
}

export function checkHintKey(id: SetupCheckId): TranslationKey | null {
	return CHECK_HINT_KEYS[id] ?? null;
}

export function checkStatusLabelKey(status: SetupCheckStatus): TranslationKey {
	return STATUS_LABEL_KEYS[status];
}

export function checkStatusDetailKey(status: SetupCheckStatus): TranslationKey {
	return STATUS_DETAIL_KEYS[status];
}

/** Copyable environment snippet for checks that need attention. */
export function environmentSnippet(check: SetupCheck): string | null {
	if (check.status !== 'needs_attention' || !check.suggested) return null;
	if (check.id === 'public_url') return `FLORA_APP__BASE_URL=${check.suggested}`;
	if (check.id === 'cors_origin') return `FLORA_APP__CORS_ORIGINS=["${check.suggested}"]`;
	return null;
}

const SUMMARY_FIELD_BY_STATUS: Record<SetupCheckStatus, keyof SetupSummary> = {
	ok: 'ok',
	needs_attention: 'needsAttention',
	optional: 'optional',
	unavailable: 'unavailable'
};

export function summarizeDiscovery(discovery: SetupDiscovery): SetupSummary {
	const summary: SetupSummary = { ok: 0, needsAttention: 0, optional: 0, unavailable: 0 };
	for (const check of discovery.checks) {
		summary[SUMMARY_FIELD_BY_STATUS[check.status]] += 1;
	}
	return summary;
}

/** Suggested organization name from the server, trimmed and capped. */
export function suggestedOrganizationName(discovery: SetupDiscovery | null): string {
	const suggested = discovery?.detected.suggested_organization_name.trim() ?? '';
	return suggested ? suggested.slice(0, 60) : 'Flora';
}

/** Mirrors the backend admin e-mail rules for inline validation. */
export function isValidSetupEmail(raw: string): boolean {
	const email = raw.trim().toLowerCase();
	if (!email || email.length > 255 || /\s/.test(email)) return false;
	const at = email.indexOf('@');
	if (at <= 0 || at !== email.lastIndexOf('@')) return false;
	const local = email.slice(0, at);
	if (local.startsWith('.') || local.endsWith('.') || local.includes('..')) return false;
	const domain = email.slice(at + 1);
	return (
		domain.length > 0 &&
		domain.includes('.') &&
		!domain.startsWith('.') &&
		!domain.endsWith('.') &&
		!domain.includes('@') &&
		domain.split('.').every((label) => label.length > 0)
	);
}

/** Fetches and validates the first-run discovery payload. */
export async function fetchSetupDiscovery(
	apiBaseUrl: string,
	fetchImpl: typeof fetch = fetch
): Promise<SetupDiscoveryResult> {
	try {
		const response = await fetchImpl(`${apiBaseUrl}/api/v1/bootstrap/discovery`, {
			headers: { Accept: 'application/json' }
		});
		if (response.status === 410) return { kind: 'configured' };
		if (!response.ok) return { kind: 'error' };
		const data: unknown = await response.json();
		const discovery = parseSetupDiscovery(data);
		return discovery ? { kind: 'ok', discovery } : { kind: 'error' };
	} catch {
		return { kind: 'error' };
	}
}

/** Reads the public bootstrap availability flag (fail-closed on errors). */
export async function isSetupAvailable(
	apiBaseUrl: string,
	fetchImpl: typeof fetch = fetch
): Promise<boolean> {
	try {
		const response = await fetchImpl(`${apiBaseUrl}/api/v1/bootstrap/status`);
		if (!response.ok) return false;
		const data: unknown = await response.json();
		return isRecord(data) && data.available === true;
	} catch {
		return false;
	}
}
