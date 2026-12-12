import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import path from 'node:path';
import { format, t } from '../../src/lib/i18n';

const REPO_ROOT = path.resolve(import.meta.dirname, '../../../..');

const API_ORIGIN = process.env.E2E_API_ORIGIN ?? 'http://127.0.0.1:3000';
const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR?.trim() ?? '';
const INITIAL_PASSWORD = 'SenhaInicial@123456';
const MID_PASSWORD = 'SenhaForcada@123456';
const FINAL_PASSWORD = 'SenhaVoluntaria@123';

async function capture(page: Page, filename: string): Promise<void> {
	if (!SCREENSHOT_DIR) return;
	mkdirSync(SCREENSHOT_DIR, { recursive: true });
	await page.screenshot({ path: path.join(SCREENSHOT_DIR, filename), fullPage: true });
}

// A suíte roda de um único IP sob o limiter geral (100 req/min): este arquivo
// roda por último, logo após o seed-flow — as chamadas de setup repetem em
// 429 até cruzar para a próxima janela (falha remota observada no ciclo 221).
async function callWithRateLimitRetry<T>(
	thunk: () => Promise<T>,
	isOk: (result: T) => boolean
): Promise<T> {
	let last = await thunk();
	for (let attempt = 0; !isOk(last) && attempt < 40; attempt++) {
		await new Promise((resolve) => setTimeout(resolve, 2000));
		last = await thunk();
	}
	return last;
}

function firstRoleId(payload: unknown): string | undefined {
	if (Array.isArray(payload)) return (payload[0] as { id?: string } | undefined)?.id;
	const record = payload as { roles?: Array<{ id?: string }>; items?: Array<{ id?: string }> };
	return record.roles?.[0]?.id ?? record.items?.[0]?.id;
}

// Arquivos anteriores auto-selecionam a org e rotacionam o jti mintado (uso
// único): re-semeiar a sessão smoke no início restaura o jti do storageState
// (mesmo padrão do workspace-import-json).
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

// Último na ordem alfabética de propósito: auto-selecionar a org rotaciona o
// jti mintado (uso único) — nada roda depois deste arquivo para ser afetado.
test('troca voluntária encerrando outra sessão exibe o aviso com a contagem', async ({
	page,
	browser,
	request
}) => {
	test.setTimeout(180_000);
	const suffix = crypto.randomUUID().slice(0, 8);
	const memberEmail = `membro221-${suffix}@exemplo.com`;

	reseedAliceSession();
	// Sessão alice (storageState) seleciona a org seed e expõe o token rotacionado.
	// A auto-seleção faz GET /organizations + POST select-organization sob o
	// limiter geral mono-IP da suíte: um 429 em qualquer chamada deixa a
	// página parada em /select-org (falha remota determinística no ciclo 223,
	// após o caso novo do import-json congestionar a janela) — revisitar
	// cruza a janela, mesmo espírito do retry de setup do ciclo 221.
	await page.goto('/select-org');
	for (let attempt = 0; attempt < 14; attempt++) {
		try {
			await expect(page).toHaveURL(/\/tasks$/, { timeout: 6_000 });
			break;
		} catch {
			// A página não retenta o carregamento após um 429: cada reload
			// remonta o componente e re-dispara a auto-seleção; o loop cruza
			// a janela de 60s do limiter mesmo partindo de bucket cheio.
			await page.reload();
		}
	}
	await expect(page).toHaveURL(/\/tasks$/, { timeout: 5_000 });
	const aliceToken = await page.evaluate(() => {
		const raw = localStorage.getItem('flora.auth.v1');
		return raw ? (JSON.parse(raw) as { token?: string }).token : undefined;
	});
	expect(aliceToken, 'token alice pós-seleção').toBeTruthy();

	const rolesResponse = await callWithRateLimitRetry(
		() =>
			request.get(`${API_ORIGIN}/api/v1/roles`, {
				headers: { Authorization: `Bearer ${aliceToken}` }
			}),
		(response) => response.status() === 200
	);
	expect(rolesResponse.status(), 'listar papéis').toBe(200);
	const roleId = firstRoleId(await rolesResponse.json());
	expect(roleId, 'papel presente').toBeTruthy();

	const provisioned = await callWithRateLimitRetry(
		() =>
			request.post(`${API_ORIGIN}/api/v1/roles/members`, {
				headers: { Authorization: `Bearer ${aliceToken}` },
				data: {
					email: memberEmail,
					role_id: roleId,
					display_name: 'Membro 221',
					password: INITIAL_PASSWORD
				}
			}),
		(response) => response.status() === 201
	);
	expect(provisioned.status(), 'provisionar membro sinalizado').toBe(201);

	// Sessão do membro (contexto limpo): login sinalizado → troca forçada.
	const memberContext = await browser.newContext();
	try {
		const memberPage = await memberContext.newPage();
		await memberPage.goto('/login');
		await memberPage.getByPlaceholder(t['auth.login.emailPlaceholder']).fill(memberEmail);
		await memberPage.getByPlaceholder(t['auth.login.passwordPlaceholder']).fill(INITIAL_PASSWORD);
		await memberPage.getByRole('button', { name: t['auth.login.submit'], exact: true }).click();
		await memberPage.waitForURL('**/change-password', { timeout: 15_000 });
		await memberPage.locator('#currentPassword').fill(INITIAL_PASSWORD);
		await memberPage.locator('#newPassword').fill(MID_PASSWORD);
		await memberPage.locator('#confirmPassword').fill(MID_PASSWORD);
		await memberPage
			.getByRole('button', { name: t['auth.changePassword.submit'], exact: true })
			.click();
		try {
			await memberPage.waitForURL('**/tasks', { timeout: 15_000 });
		} catch {
			await memberPage.getByRole('button', { name: t['org.select'], exact: true }).first().click();
			await memberPage.waitForURL('**/tasks', { timeout: 15_000 });
		}

		// Segunda sessão viva do mesmo usuário (via API, sem UI).
		const secondLogin = await callWithRateLimitRetry(
			() =>
				request.post(`${API_ORIGIN}/api/v1/auth/password/login`, {
					data: { email: memberEmail, password: MID_PASSWORD }
				}),
			(response) => response.status() === 200
		);
		expect(secondLogin.status(), 'segundo login cria a sessão a ser revogada').toBe(200);

		// Troca voluntária em settings encerra a segunda sessão e avisa a contagem.
		await memberPage.goto('/settings');
		await expect(
			memberPage.getByRole('heading', { name: t['settings.password.title'], exact: true })
		).toBeVisible();
		await memberPage.locator('#currentPassword').fill(MID_PASSWORD);
		await memberPage.locator('#newPassword').fill(FINAL_PASSWORD);
		await memberPage.locator('#confirmPassword').fill(FINAL_PASSWORD);
		await memberPage
			.getByRole('button', { name: t['auth.changePassword.submit'], exact: true })
			.click();
		await expect(
			memberPage.getByText(format('settings.passwordChangedWithRevoked', { revoked: 1 }))
		).toBeVisible();
		await capture(memberPage, 'revoked-notice-success.png');
	} finally {
		await memberContext.close();
	}
});
