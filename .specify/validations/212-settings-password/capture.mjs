// Captura real (headless) da troca voluntária em settings — ciclo 212 / spec 194.
// Pré-condições: API local em API_ORIGIN com DB fresco migrado; frontend buildado
// e servido em WEB_ORIGIN (preview). Credenciais são fixtures sintéticas locais
// descartáveis (mesmo estilo dos contratos), nunca reutilizadas fora daqui.
//
// Uso (de apps/frontend, após `bun install`):
//   node ../.specify/validations/212-settings-password/capture.mjs
import { chromium } from '../../../apps/frontend/node_modules/playwright/index.mjs';
import { mkdirSync } from 'node:fs';

const API = process.env.API_ORIGIN ?? 'http://127.0.0.1:3000';
const WEB = process.env.WEB_ORIGIN ?? 'http://127.0.0.1:4173';
const SHOT_DIR = process.env.SHOT_DIR ?? '/tmp/opencode/212-shots';
const ADMIN_EMAIL = 'admin212@exemplo.com';
const ADMIN_PASSWORD = 'SenhaAdmin@123456';
const MEMBER_EMAIL = 'provisionado212@exemplo.com';
const INITIAL_PASSWORD = 'SenhaInicial@123456';
const MID_PASSWORD = 'SenhaForcada@123456';
const FINAL_PASSWORD = 'SenhaVoluntaria@123';

mkdirSync(SHOT_DIR, { recursive: true });

function assert(condition, message) {
	if (!condition) throw new Error(`ASSERT: ${message}`);
	console.log(`OK ${message}`);
}

async function json(method, path, body, token) {
	const response = await fetch(`${API}${path}`, {
		method,
		headers: {
			'Content-Type': 'application/json',
			...(token ? { Authorization: `Bearer ${token}` } : {})
		},
		body: body === undefined ? undefined : JSON.stringify(body)
	});
	const text = await response.text();
	let data = null;
	try {
		data = JSON.parse(text);
	} catch {
		data = text;
	}
	return { status: response.status, data };
}

function firstRoleId(payload) {
	if (Array.isArray(payload)) return payload[0]?.id;
	return payload?.roles?.[0]?.id ?? payload?.items?.[0]?.id ?? payload?.data?.[0]?.id;
}

// 1. Bootstrap + provisionamento com senha inicial (usuário nasce sinalizado).
const boot = await json('POST', '/api/v1/bootstrap', {
	organization_name: 'Flora 212',
	admin_email: ADMIN_EMAIL,
	admin_password: ADMIN_PASSWORD
});
assert(boot.status === 201 || boot.status === 200, `bootstrap status=${boot.status}`);
const adminToken = boot.data.session_token;
assert(typeof adminToken === 'string' && adminToken.length > 0, 'admin session_token presente');

const roles = await json('GET', '/api/v1/roles', undefined, adminToken);
assert(roles.status === 200, `list roles status=${roles.status}`);
const roleId = firstRoleId(roles.data);
assert(typeof roleId === 'string', `role_id resolvido: ${String(roleId)}`);

const member = await json(
	'POST',
	'/api/v1/roles/members',
	{
		email: MEMBER_EMAIL,
		role_id: roleId,
		display_name: 'Provisionado 212',
		password: INITIAL_PASSWORD
	},
	adminToken
);
assert(member.status === 201 || member.status === 200, `provision member status=${member.status}`);

// 2. Browser headless: fluxo forçado (spec 192) até selecionar a organização.
const browser = await chromium.launch({ headless: true });
try {
	const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
	await page.goto(`${WEB}/login`, { waitUntil: 'domcontentloaded' });
	await page.getByPlaceholder('voce@exemplo.com').fill(MEMBER_EMAIL);
	await page.getByPlaceholder('Senha').fill(INITIAL_PASSWORD);
	await page.getByRole('button', { name: 'Entrar', exact: true }).click();
	await page.waitForURL('**/change-password', { timeout: 15_000 });
	assert(page.url().endsWith('/change-password'), `login sinalizado pousou em ${page.url()}`);
	await page.locator('#currentPassword').fill(INITIAL_PASSWORD);
	await page.locator('#newPassword').fill(MID_PASSWORD);
	await page.locator('#confirmPassword').fill(MID_PASSWORD);
	await page.getByRole('button', { name: 'Trocar senha e continuar', exact: true }).click();
	await page.waitForURL('**/select-org', { timeout: 15_000 });
	// A página auto-seleciona quando há uma única organização; clica só se precisar.
	try {
		await page.waitForURL('**/tasks', { timeout: 10_000 });
	} catch {
		await page.getByRole('button', { name: 'Selecionar', exact: true }).first().click();
		await page.waitForURL('**/tasks', { timeout: 15_000 });
	}
	assert(page.url().endsWith('/tasks'), `org selecionada, pousou em ${page.url()}`);

	// 3. Troca voluntária em /settings (spec 194).
	await page.goto(`${WEB}/settings`, { waitUntil: 'domcontentloaded' });
	await page.getByRole('heading', { name: 'Senha', exact: true }).waitFor({ timeout: 15_000 });
	assert(true, 'seção Senha visível em settings para sessão por senha');
	await page.screenshot({ path: `${SHOT_DIR}/212-settings.png` });
	console.log(`SHOT ${SHOT_DIR}/212-settings.png`);

	await page.locator('#currentPassword').fill(MID_PASSWORD);
	await page.locator('#newPassword').fill(FINAL_PASSWORD);
	await page.locator('#confirmPassword').fill(FINAL_PASSWORD);
	await page.getByRole('button', { name: 'Trocar senha e continuar', exact: true }).click();
	await page.getByText('Senha alterada com sucesso.').waitFor({ timeout: 15_000 });
	assert(page.url().endsWith('/settings'), 'permaneceu em /settings após a troca voluntária');
	await page.screenshot({ path: `${SHOT_DIR}/212-settings-after.png` });
	console.log(`SHOT ${SHOT_DIR}/212-settings-after.png`);
} finally {
	await browser.close();
}

// 4. Prova backend: senha final entra sem flag; senha forçada morre.
const relogin = await json('POST', '/api/v1/auth/password/login', {
	email: MEMBER_EMAIL,
	password: FINAL_PASSWORD
});
assert(relogin.status === 200, `relogin senha final status=${relogin.status}`);
assert(relogin.data.must_change_password === false, 'flag limpo após trocas (API)');

const oldLogin = await json('POST', '/api/v1/auth/password/login', {
	email: MEMBER_EMAIL,
	password: MID_PASSWORD
});
assert(oldLogin.status === 401, `senha anterior rejeitada status=${oldLogin.status}`);

console.log('CAPTURE PASS');
