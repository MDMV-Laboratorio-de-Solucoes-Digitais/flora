import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import path from 'node:path';
import { format, t } from '../../src/lib/i18n';

const ACME_ID = '11111111-1111-1111-1111-111111111111';
const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR?.trim() ?? '';
const REPO_ROOT = path.resolve(import.meta.dirname, '../../../..');

function runSql(sql: string): void {
	execFileSync(
		'psql',
		['-v', 'ON_ERROR_STOP=1', '-h', '127.0.0.1', '-U', 'postgres', '-d', 'flora', '-c', sql],
		{ env: { ...process.env, PGPASSWORD: process.env.PGPASSWORD ?? 'postgres' }, stdio: 'pipe' }
	);
}

async function capture(page: Page, filename: string): Promise<void> {
	if (!SCREENSHOT_DIR) return;
	mkdirSync(SCREENSHOT_DIR, { recursive: true });
	await page.screenshot({ path: path.join(SCREENSHOT_DIR, filename), fullPage: true });
}

// Visitar /tasks auto-seleciona a única organização e rotaciona o jti mintado
// (uso único): ao final, re-aplicamos o smoke-session para restaurar a sessão
// dos arquivos seguintes (password-routes roda depois deste e não se re-semeia;
// seed-flow e workspace-export já se protegem nos próprios preludes — ciclo 188).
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
test('importa tarefas de um JSON e mostra o resumo', async ({ page }) => {
	test.setTimeout(180_000);
	const suffix = crypto.randomUUID().slice(0, 8);
	const validTitle = `import json e2e ${suffix}`;
	runSql(
		`DELETE FROM tasks WHERE organization_id = '${ACME_ID}'::uuid AND title LIKE 'import json e2e %';`
	);

	await page.goto('/tasks');
	await expect(page).toHaveURL(/\/tasks$/);
	// A auto-seleção de org recarrega a sessão: esperar a rede assentar garante
	// a hidratação do onchange antes do setInputFiles (corrida observada na 1ª rodada).
	await page.waitForLoadState('networkidle');
	// .first(): o input type=file também expõe role button com o mesmo nome acessível.
	await expect(
		page.getByRole('button', { name: t['tasks.importJson'], exact: true }).first()
	).toBeEnabled();

	const payload = JSON.stringify({
		tasks: [{ title: validTitle, description: 'via json', status: 'InProgress' }, { title: '  ' }]
	});
	await page.getByLabel(t['tasks.importJson']).setInputFiles({
		name: 'tasks.json',
		mimeType: 'application/json',
		buffer: Buffer.from(payload)
	});

	await expect(page.getByText(format('tasks.imported', { imported: 1, skipped: 1 }))).toBeVisible();
	await expect(page.getByText('L2: title is required')).toBeVisible();
	await expect(page.getByText(validTitle)).toBeVisible();
	await capture(page, 'import-json-success.png');
	reseedAliceSession();
});
