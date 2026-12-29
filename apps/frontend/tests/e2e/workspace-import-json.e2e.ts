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

// O nome ordena este arquivo por último de propósito: visitar /tasks
// auto-seleciona a única organização e rotaciona o jti mintado (uso único),
// o que quebraria os arquivos seguintes (seed-flow/workspace-export). Como
// último, basta re-semeiar no início — mesmo padrão do workspace-export.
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
// Visitar /tasks auto-seleciona a org (GET + POST sob o limiter geral
// mono-IP da suíte): um 429 deixa a página parada em /select-org e ela não
// retenta sozinha — reloads até pousar cruzam a janela (padrão do ciclo 223).
async function gotoTasks(page: Page): Promise<void> {
	await page.goto('/tasks');
	for (let attempt = 0; attempt < 12; attempt++) {
		try {
			await expect(page).toHaveURL(/\/tasks$/, { timeout: 5000 });
			// As permissões também carregam sob o limiter: um 429 nelas deixa
			// canWriteTasks falso e os botões de import nem renderizam.
			await expect(
				page.getByRole('button', { name: t['tasks.importJson'], exact: true }).first()
			).toBeEnabled({ timeout: 5000 });
			return;
		} catch {
			await page.reload();
		}
	}
	await expect(page).toHaveURL(/\/tasks$/, { timeout: 5000 });
}

// O limiter geral mono-IP da suíte (100 req/60s) pode responder 429 no refresh
// automático que o import dispara depois de criar as tarefas: o toast de
// sucesso aparece, mas a lista fica stale até a janela reabrir. A importação
// em si já concluiu no servidor; espera e recarrega a rota atual (/tasks) até
// o quadro renderizar a tarefa, com teto de ~75s para caber no timeout do
// teste e mantendo a asserção final de que ela aparece na UI (sem afrouxar).
async function expectTaskTitleVisible(page: Page, title: string): Promise<void> {
	const deadline = Date.now() + 75_000;
	for (let attempt = 0; attempt < 12 && Date.now() < deadline; attempt += 1) {
		try {
			await expect(page.getByText(title)).toBeVisible({ timeout: 3000 });
			return;
		} catch {
			await page.waitForTimeout(4000);
			await page.reload();
			await page.waitForLoadState('networkidle');
		}
	}
	await expect(page.getByText(title)).toBeVisible({ timeout: 5000 });
}

test('importa tarefas de um JSON e mostra o resumo', async ({ page }) => {
	test.setTimeout(180_000);
	const suffix = crypto.randomUUID().slice(0, 8);
	const validTitle = `import json e2e ${suffix}`;
	runSql(
		`DELETE FROM tasks WHERE organization_id = '${ACME_ID}'::uuid AND title LIKE 'import json e2e %';`
	);

	reseedAliceSession();
	await gotoTasks(page);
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
	await expectTaskTitleVisible(page, validTitle);
	await capture(page, 'import-json-success.png');
});

// Alice (dev-seed.sql) — sessão smoke minted/re-semeada; selecioná-la como
// responsável dispensa task:assign (a guarda completa é da spec 204/backend).
const ALICE_ID = '22222222-2222-2222-2222-222222222222';

function runSqlScalar(sql: string): string {
	return execFileSync(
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
			'-t',
			'-A',
			'-c',
			sql
		],
		{ env: { ...process.env, PGPASSWORD: process.env.PGPASSWORD ?? 'postgres' }, encoding: 'utf8' }
	).trim();
}

test('importa JSON atribuindo o responsável selecionado aos itens sem assignee_id', async ({
	page
}) => {
	test.setTimeout(180_000);
	const suffix = crypto.randomUUID().slice(0, 8);
	const assignedTitle = `import assignee e2e ${suffix}`;
	const explicitNullTitle = `import assignee nulo ${suffix}`;
	runSql(
		`DELETE FROM tasks WHERE organization_id = '${ACME_ID}'::uuid AND (title LIKE 'import assignee e2e %' OR title LIKE 'import assignee nulo %');`
	);

	reseedAliceSession();
	await gotoTasks(page);
	await page.waitForLoadState('networkidle');
	await expect(
		page.getByRole('button', { name: t['tasks.importJson'], exact: true }).first()
	).toBeEnabled();

	const assigneeSelect = page.getByLabel(t['tasks.importAssignee']);
	await expect(assigneeSelect).toBeEnabled();
	await assigneeSelect.selectOption(ALICE_ID);

	const payload = JSON.stringify({
		tasks: [{ title: assignedTitle }, { title: explicitNullTitle, assignee_id: null }]
	});
	await page.getByLabel(t['tasks.importJson']).setInputFiles({
		name: 'tasks-assignee.json',
		mimeType: 'application/json',
		buffer: Buffer.from(payload)
	});

	await expect(page.getByText(format('tasks.imported', { imported: 2, skipped: 0 }))).toBeVisible();
	await expectTaskTitleVisible(page, assignedTitle);

	// O item sem o campo recebe o selecionado; o `null` explícito é preservado (spec 205 FR-002).
	const assignedAssignee = runSqlScalar(
		`SELECT assignee_id::text FROM tasks WHERE organization_id = '${ACME_ID}'::uuid AND title = '${assignedTitle}';`
	);
	expect(assignedAssignee).toBe(ALICE_ID);
	const explicitNullAssignee = runSqlScalar(
		`SELECT coalesce(assignee_id::text, '<null>') FROM tasks WHERE organization_id = '${ACME_ID}'::uuid AND title = '${explicitNullTitle}';`
	);
	expect(explicitNullAssignee).toBe('<null>');

	await capture(page, 'import-assignee-success.png');
});

test('importa CSV atribuindo o responsável selecionado às linhas sem a coluna', async ({
	page
}) => {
	test.setTimeout(180_000);
	const suffix = crypto.randomUUID().slice(0, 8);
	const csvTitle = `import csv e2e ${suffix}`;
	runSql(
		`DELETE FROM tasks WHERE organization_id = '${ACME_ID}'::uuid AND title LIKE 'import csv e2e %';`
	);

	reseedAliceSession();
	await gotoTasks(page);
	await page.waitForLoadState('networkidle');
	await expect(
		page.getByRole('button', { name: t['tasks.importJson'], exact: true }).first()
	).toBeEnabled();

	const assigneeSelect = page.getByLabel(t['tasks.importAssignee']);
	await expect(assigneeSelect).toBeEnabled();
	await assigneeSelect.selectOption(ALICE_ID);

	const csv = `title,description\n${csvTitle},via csv\n`;
	await page.getByLabel(t['tasks.import']).setInputFiles({
		name: 'tasks.csv',
		mimeType: 'text/csv',
		buffer: Buffer.from(csv)
	});

	await expect(page.getByText(format('tasks.imported', { imported: 1, skipped: 0 }))).toBeVisible();
	await expectTaskTitleVisible(page, csvTitle);

	// O campo do formulário atribui as linhas sem a coluna (spec 206).
	const csvAssignee = runSqlScalar(
		`SELECT assignee_id::text FROM tasks WHERE organization_id = '${ACME_ID}'::uuid AND title = '${csvTitle}';`
	);
	expect(csvAssignee).toBe(ALICE_ID);

	await capture(page, 'import-csv-assignee-success.png');
});
