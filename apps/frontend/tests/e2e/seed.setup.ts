import { expect, request, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';

const REPO_ROOT = path.resolve(import.meta.dirname, '../../../..');
const AUTH_FILE = path.resolve(import.meta.dirname, '../../playwright/.auth/alice.json');
const BOB_AUTH_FILE = path.resolve(import.meta.dirname, '../../playwright/.auth/bob.json');
const API_ORIGIN = process.env.E2E_API_ORIGIN ?? 'http://127.0.0.1:3000';
const FRONTEND_ORIGIN = process.env.E2E_FRONTEND_ORIGIN ?? 'http://127.0.0.1:4173';
const ACME_ID = '11111111-1111-1111-1111-111111111111';
const BOB_ID = '33333333-3333-3333-3333-333333333333';
const BOB_JTI = '018f0000-0000-7000-8000-000000000002';

function mintSession(storageState: string, extraArguments: string[] = []): void {
	execFileSync(
		'cargo',
		[
			'run',
			'-q',
			'-p',
			'flora-core',
			'--bin',
			'flora-mint-session',
			'--features',
			'dev-mint',
			'--',
			'--storage-state',
			storageState,
			'--frontend-origin',
			FRONTEND_ORIGIN,
			...extraArguments
		],
		{ cwd: REPO_ROOT, stdio: 'pipe' }
	);
}

// Positive drift guard: wrong secret, expired token or a missing session row
// must fail setup before the browser smoke starts.
async function expectAcmeAccess(storageState: string): Promise<void> {
	const stored = JSON.parse(readFileSync(storageState, 'utf8')) as {
		origins: Array<{ localStorage: Array<{ name: string; value: string }> }>;
	};
	const raw = stored.origins[0]?.localStorage.find((item) => item.name === 'flora.auth.v1')?.value;
	expect(raw, 'storageState must contain flora.auth.v1').toBeTruthy();
	const auth = JSON.parse(raw as string) as { token: string };
	const token = auth.token;
	const api = await request.newContext();
	try {
		const response = await api.get(`${API_ORIGIN}/api/v1/organizations`, {
			headers: { Authorization: `Bearer ${token}` }
		});
		expect(response.status(), 'minted token must be accepted by the API').toBe(200);
		const orgs = (await response.json()) as Array<{ id: string }>;
		expect(orgs).toEqual(expect.arrayContaining([expect.objectContaining({ id: ACME_ID })]));
	} finally {
		await api.dispose();
	}
}

test('seed database and mint browser auth state', async () => {
	// The gated minter may need a first-time build of its optional deps on CI.
	test.setTimeout(180_000);
	// The API webServer applies migrations on boot; seed reference data and the
	// pre-selection session with the documented compose credentials.
	for (const sql of ['dev-seed.sql', 'scripts/dev-smoke-session.sql']) {
		execFileSync(
			'psql',
			[
				'-v',
				'ON_ERROR_STOP=1',
				'-h',
				'127.0.0.1',
				'-U',
				'postgres',
				'-d',
				'flora',
				'-f',
				path.resolve(REPO_ROOT, sql)
			],
			{ env: { ...process.env, PGPASSWORD: process.env.PGPASSWORD ?? 'postgres' }, stdio: 'pipe' }
		);
	}

	mintSession(AUTH_FILE);
	mintSession(BOB_AUTH_FILE, ['--user-id', BOB_ID, '--jti', BOB_JTI, '--email', 'bob@acme.test']);

	await expectAcmeAccess(AUTH_FILE);
	await expectAcmeAccess(BOB_AUTH_FILE);
});
