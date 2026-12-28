import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { t } from '../../src/lib/i18n';
import { WCAG_22_AA_TAGS, summarizeWcagAudit } from '../../src/lib/utils/a11yAudit';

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

async function settleAnimations(page: Page): Promise<void> {
	await page.evaluate(async () => {
		await Promise.allSettled(
			document.getAnimations({ subtree: true }).map((animation) => animation.finished)
		);
		await new Promise<void>((resolve) =>
			requestAnimationFrame(() => requestAnimationFrame(() => resolve()))
		);
	});
}

async function enableDarkMode(page: Page): Promise<void> {
	await page.emulateMedia({ colorScheme: 'dark' });
	await page.evaluate(() => {
		try {
			localStorage.setItem('flora.theme', 'dark');
		} catch {
			// Ignore storage access errors in restricted contexts.
		}
		document.documentElement.classList.add('dark');
	});
	await settleAnimations(page);
}

async function auditAccessibility(page: Page, route: string): Promise<void> {
	await settleAnimations(page);
	const results = await new AxeBuilder({ page }).withTags([...WCAG_22_AA_TAGS]).analyze();
	const { findings, summary } = summarizeWcagAudit(route, results.violations);
	process.stdout.write(`${summary}\n`);
	test.info().annotations.push({ type: 'wcag-axe', description: summary });
	expect(findings, summary).toEqual([]);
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

test.describe('factory jobs — axe WCAG 2.2 AA e fluxo (spec 229)', () => {
	test('tabela/quadro, checklist, mídia acessível e axe (light + dark)', async ({ page }) => {
		test.setTimeout(180_000);
		reseedAliceSession();
		// O teste cobre UI/a11y com fixture interceptada no browser; o proxy real
		// /api/factory-jobs é coberto em factory-jobs-server.test.ts (hub real [NV]).
		await page.route('**/api/v1/roles/me', async (route) => {
			await route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({ role_id: 'r-acme', role_name: 'Admin', permissions: ['*'] })
			});
		});
		await page.route('**/api/factory-jobs', async (route) => {
			await route.fulfill({ status: 200, contentType: 'application/json', body: okFixture });
		});

		await page.goto('/login');
		await mergeStoredAuth(page, { organizationId: ACME_ID });
		await page.goto('/factory');

		await expect(page.getByRole('heading', { name: t['factory.title'], level: 1 })).toBeVisible();
		for (const meta of [
			t['factory.queue.running'],
			t['factory.queue.awaitingApproval'],
			t['factory.queue.needsAttention'],
			t['factory.queue.readyForDelivery']
		]) {
			await expect(page.getByText(meta, { exact: true }).first()).toBeVisible();
		}
		await expect(page.getByRole('table')).toBeVisible();
		await expect(page.getByText('Apto para aprovação', { exact: true })).toBeVisible();
		await expect(page.getByText('N/A — sem superfície de usuário')).toBeVisible();
		await capture(page, '01-factory-table.png');
		await auditAccessibility(page, '/factory (tabela)');

		const boardButton = page.getByRole('button', { name: t['factory.viewBoard'], exact: true });
		await boardButton.click();
		await expect(page).toHaveURL(/view=board/);
		await expect(page.getByTestId('factory-board')).toBeVisible();
		await expect(page.getByText('WIP 2', { exact: true })).toBeVisible();
		await capture(page, '02-factory-board.png');
		await auditAccessibility(page, '/factory (quadro)');

		const mediaTrigger = page.getByRole('button', {
			name: /Abrir prévia da mídia: Prévia de mídia do job approve-1/
		});
		await mediaTrigger.focus();
		await expect(page.getByRole('dialog')).toBeVisible();
		await expect(page.getByRole('img', { name: 'Prévia azul da entrega' })).toBeVisible();
		await expect(page.getByText('Prévia de mídia do job approve-1')).toBeVisible();
		await capture(page, '03-factory-media-dialog.png');
		await auditAccessibility(page, '/factory (diálogo de mídia)');
		await page.keyboard.press('Escape');
		await expect(page.getByRole('dialog')).not.toBeVisible();

		await enableDarkMode(page);
		await auditAccessibility(page, '/factory (dark mode)');
	});
});
