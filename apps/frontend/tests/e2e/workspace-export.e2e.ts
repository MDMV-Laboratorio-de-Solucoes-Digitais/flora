import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { t } from '../../src/lib/i18n';

const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR?.trim() ?? '';
const REPO_ROOT = path.resolve(import.meta.dirname, '../../../..');

async function capture(page: Page, filename: string): Promise<void> {
	if (!SCREENSHOT_DIR) return;
	mkdirSync(SCREENSHOT_DIR, { recursive: true });
	await page.screenshot({ path: path.join(SCREENSHOT_DIR, filename), fullPage: true });
}

// The seed-flow smoke rotates Alice's injected jti (select-organization), so
// re-apply the smoke session seed to make the storage-state token valid again
// (idempotent by design, same prelude seed-flow uses).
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

test('workspace export downloads the full workspace JSON from /tasks', async ({ page }) => {
	reseedAliceSession();

	await page.goto('/select-org');
	await expect(page).toHaveURL(/\/tasks$/);
	await expect(page.getByRole('heading', { name: t['tasks.title'], level: 1 })).toBeVisible();
	await capture(page, 'workspace-export-tasks.png');

	const exportButton = page.getByRole('button', { name: t['tasks.exportWorkspace'] });
	await expect(exportButton).toBeVisible();
	await expect(exportButton).toBeEnabled();

	const downloadPromise = page.waitForEvent('download');
	await exportButton.click();
	const download = await downloadPromise;
	const filename = download.suggestedFilename();
	const workspaceFromFilename = /^flora-workspace-([0-9a-f-]{36})-export\.json$/.exec(
		filename
	)?.[1];
	expect(workspaceFromFilename, `unexpected download filename: ${filename}`).toBeTruthy();

	const downloadPath = await download.path();
	expect(downloadPath).toBeTruthy();
	const body = JSON.parse(readFileSync(downloadPath as string, 'utf8')) as {
		workspace: { id: string };
		organization_id: string;
		tasks: unknown[];
		notes: unknown[];
		channels: Array<{ messages: unknown[] }>;
		files: unknown[];
	};
	expect(body.workspace.id).toBe(workspaceFromFilename);
	expect(body.organization_id).toBe('11111111-1111-1111-1111-111111111111');
	expect(Array.isArray(body.tasks)).toBe(true);
	expect(Array.isArray(body.channels)).toBe(true);
	expect(body.channels.length).toBeGreaterThan(0);
	expect(Array.isArray(body.channels[0]?.messages)).toBe(true);

	await expect(page.getByText(t['tasks.workspaceExported'])).toBeVisible();
});
