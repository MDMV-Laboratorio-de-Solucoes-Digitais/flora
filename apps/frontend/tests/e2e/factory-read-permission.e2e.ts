import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { t } from '../../src/lib/i18n';

const ACME_ID = '11111111-1111-1111-1111-111111111111';
const REPO_ROOT = path.resolve(import.meta.dirname, '../../../..');
const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR?.trim() ?? '';
const okFixture = readFileSync(
	path.resolve(import.meta.dirname, '../fixtures/factory-jobs/ok.json'),
	'utf8'
);

function reseedAliceSession(): void {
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
			path.resolve(REPO_ROOT, 'scripts/dev-smoke-session.sql')
		],
		{ env: { ...process.env, PGPASSWORD: process.env.PGPASSWORD ?? 'postgres' }, stdio: 'pipe' }
	);
}

async function mergeStoredAuth(page: Page, patch: Record<string, unknown>): Promise<void> {
	await page.evaluate((patchJson) => {
		const raw = localStorage.getItem('flora.auth.v1');
		if (!raw) throw new Error('flora.auth.v1 ausente no storageState');
		const auth = JSON.parse(raw) as Record<string, unknown>;
		Object.assign(auth, JSON.parse(patchJson) as Record<string, unknown>);
		localStorage.setItem('flora.auth.v1', JSON.stringify(auth));
	}, JSON.stringify(patch));
}

async function capture(page: Page, filename: string): Promise<void> {
	if (!SCREENSHOT_DIR) return;
	mkdirSync(SCREENSHOT_DIR, { recursive: true });
	await page.screenshot({ path: path.join(SCREENSHOT_DIR, filename), fullPage: true });
}

async function settle(page: Page): Promise<void> {
	await page.evaluate(async () => {
		await document.fonts.ready;
		await new Promise<void>((resolve) =>
			requestAnimationFrame(() => requestAnimationFrame(() => resolve()))
		);
	});
}

test.describe('factory:read — gate de permissão na sidebar e proxy (spec 230)', () => {
	test.use({ viewport: { width: 1400, height: 900 } });

	test('factory:read explícito mostra a entrada Fábrica e carrega a página', async ({ page }) => {
		test.setTimeout(120_000);
		reseedAliceSession();
		await page.route('**/api/v1/roles/me', async (route) => {
			await route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({
					role_id: 'r-swe',
					role_name: 'SWE',
					permissions: ['factory:read']
				})
			});
		});
		await page.route('**/api/factory-jobs', async (route) => {
			await route.fulfill({ status: 200, contentType: 'application/json', body: okFixture });
		});

		await page.goto('/login');
		await mergeStoredAuth(page, { organizationId: ACME_ID });
		await page.goto('/factory');

		await expect(page.getByRole('heading', { name: t['factory.title'], level: 1 })).toBeVisible();
		await expect(page.locator('a[href="/factory"]')).toBeVisible();
		await expect(page.getByRole('table')).toBeVisible();
		await settle(page);
		await capture(page, '01-factory-read-sidebar.png');
	});

	test('org:admin isolado esconde a entrada e recebe 403 no proxy', async ({ page }) => {
		test.setTimeout(120_000);
		reseedAliceSession();
		await page.route('**/api/v1/roles/me', async (route) => {
			await route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({
					role_id: 'r-admin',
					role_name: 'Admin',
					permissions: ['org:read', 'org:admin']
				})
			});
		});
		await page.route('**/api/factory-jobs', async (route) => {
			await route.fulfill({
				status: 403,
				contentType: 'application/json',
				body: JSON.stringify({ error: 'forbidden' })
			});
		});

		await page.goto('/login');
		await mergeStoredAuth(page, { organizationId: ACME_ID });
		await page.goto('/factory');

		await expect(page.getByRole('heading', { name: t['factory.title'], level: 1 })).toBeVisible();
		await expect(page.locator('a[href="/factory"]')).toHaveCount(0);
		await expect(page.getByText(t['factory.errorForbidden'], { exact: true })).toBeVisible();
		await settle(page);
		await capture(page, '02-org-admin-hidden.png');
	});
});
