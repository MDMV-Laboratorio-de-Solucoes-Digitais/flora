// Captura real (headless) do fluxo de troca forçada — ciclo 210 / spec 192.
// Pré-condições: API local em API_ORIGIN com DB fresco migrado; frontend buildado
// e servido em WEB_ORIGIN (preview). Credenciais abaixo são fixtures sintéticas
// locais descartáveis (mesmo estilo dos contratos), nunca reutilizadas fora daqui.
//
// Uso (de apps/frontend, após `bun install`):
//   node ../.specify/validations/210-forced-password-ui/capture.mjs
import { chromium } from '../../../apps/frontend/node_modules/playwright/index.mjs';
import { mkdirSync } from 'node:fs';

const API = process.env.API_ORIGIN ?? 'http://127.0.0.1:3000';
const WEB = process.env.WEB_ORIGIN ?? 'http://127.0.0.1:4173';
const SHOT_DIR = process.env.SHOT_DIR ?? '/tmp/opencode/210-shots';
const ADMIN_EMAIL = 'admin210@exemplo.com';
const ADMIN_PASSWORD = 'SenhaAdmin@123456';
const MEMBER_EMAIL = 'provisionado210@exemplo.com';
const INITIAL_PASSWORD = 'SenhaInicial@123456';
const NEW_PASSWORD = 'SenhaNova@12345678';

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

// 1. Bootstrap da org (admin) e provisionamento do membro com senha inicial.
const boot = await json('POST', '/api/v1/bootstrap', {
	organization_name: 'Flora 210',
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
		display_name: 'Provisionado 210',
		password: INITIAL_PASSWORD
	},
	adminToken
);
assert(member.status === 201 || member.status === 200, `provision member status=${member.status}`);
if (member.data && typeof member.data === 'object' && 'must_change_password' in member.data) {
	assert(member.data.must_change_password === true, 'provisionado nasce com must_change_password=true');
}

// 2. Fluxo real no browser (headless): login -> /change-password -> troca -> /select-org.
const browser = await chromium.launch({ headless: true });
try {
	const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
	await page.goto(`${WEB}/login`, { waitUntil: 'domcontentloaded' });
	await page.getByPlaceholder('voce@exemplo.com').fill(MEMBER_EMAIL);
	await page.getByPlaceholder('Senha').fill(INITIAL_PASSWORD);
	await page.getByRole('button', { name: 'Entrar', exact: true }).click();
	await page.waitForURL('**/change-password', { timeout: 15_000 });
	assert(page.url().endsWith('/change-password'), `login sinalizado pousou em ${page.url()}`);
	await page.screenshot({ path: `${SHOT_DIR}/210-change-password.png` });
	console.log(`SHOT ${SHOT_DIR}/210-change-password.png`);

	await page.locator('#currentPassword').fill(INITIAL_PASSWORD);
	await page.locator('#newPassword').fill(NEW_PASSWORD);
	await page.locator('#confirmPassword').fill(NEW_PASSWORD);
	await page.getByRole('button', { name: 'Trocar senha e continuar', exact: true }).click();
	await page.waitForURL('**/select-org', { timeout: 15_000 });
	assert(page.url().endsWith('/select-org'), `pós-troca pousou em ${page.url()}`);
	await page.screenshot({ path: `${SHOT_DIR}/210-after.png` });
	console.log(`SHOT ${SHOT_DIR}/210-after.png`);
} finally {
	await browser.close();
}

// 3. Prova backend pós-fluxo: senha nova entra sem flag; senha inicial morre.
const relogin = await json('POST', '/api/v1/auth/password/login', {
	email: MEMBER_EMAIL,
	password: NEW_PASSWORD
});
assert(relogin.status === 200, `relogin nova senha status=${relogin.status}`);
assert(relogin.data.must_change_password === false, 'flag limpo após a troca (API)');

const oldLogin = await json('POST', '/api/v1/auth/password/login', {
	email: MEMBER_EMAIL,
	password: INITIAL_PASSWORD
});
assert(oldLogin.status === 401, `senha inicial rejeitada status=${oldLogin.status}`);

console.log('CAPTURE PASS');
