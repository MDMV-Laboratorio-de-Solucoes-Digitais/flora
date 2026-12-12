import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { t } from '../../src/lib/i18n';
import { WCAG_22_AA_TAGS, summarizeWcagAudit } from '../../src/lib/utils/a11yAudit';

const ACME_ID = '11111111-1111-1111-1111-111111111111';
const REPO_ROOT = path.resolve(import.meta.dirname, '../../../..');

// Arquivos anteriores (seed-flow/workspace-export/workspace-import) rotacionam
// o jti mintado ao auto-selecionar a org; re-aplicar o smoke-session aqui
// restitui a sessão do storageState (padrão idempotente dos preludes do ciclo 188).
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

// O nome ordena este arquivo DEPOIS de seed-flow/workspace-export de propósito:
// a suíte roda de um único IP e o limiter geral é 100 req/min — casos de auth
// antes do seed-flow empurram o reload de arquivos dele para o 429 (ciclos
// 217/220). Por último, nada depois é afetado; os casos light+dark dividem a
// mesma visita (enableDarkMode sem reload, padrão do seed-flow) p/ minimizar volume.
async function settleAnimations(page: Page): Promise<void> {
	// Espelha o helper do seed-flow (ciclo 164): medir transições em curso
	// gera contraste transitório que não é a UI assentada.
	await page.evaluate(async () => {
		await Promise.allSettled(
			document.getAnimations({ subtree: true }).map((animation) => animation.finished)
		);
		await new Promise<void>((resolve) =>
			requestAnimationFrame(() => requestAnimationFrame(() => resolve()))
		);
	});
}

/** Espelha o enableDarkMode do seed-flow: media + tema persistido + classe no <html>. */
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

/** Auditoria WCAG 2.2 AA igual à do seed-flow, com escopo opcional via include do axe. */
async function auditAccessibility(page: Page, route: string, include?: string): Promise<void> {
	await settleAnimations(page);
	const builder = new AxeBuilder({ page }).withTags([...WCAG_22_AA_TAGS]);
	const results = await (include ? builder.include(include) : builder).analyze();
	const { findings, summary } = summarizeWcagAudit(route, results.violations);
	process.stdout.write(`${summary}\n`);
	test.info().annotations.push({ type: 'wcag-axe', description: summary });
	expect(findings, summary).toEqual([]);
}

/** Funde campos no auth persistido mintado (mesmo mecanismo que o AuthState lê no boot). */
async function mergeStoredAuth(page: Page, patch: Record<string, unknown>): Promise<void> {
	await page.evaluate((patchJson) => {
		const raw = localStorage.getItem('flora.auth.v1');
		if (!raw) throw new Error('flora.auth.v1 ausente no storageState');
		const auth = JSON.parse(raw) as Record<string, unknown>;
		Object.assign(auth, JSON.parse(patchJson) as Record<string, unknown>);
		localStorage.setItem('flora.auth.v1', JSON.stringify(auth));
	}, JSON.stringify(patch));
}

const SETTINGS_SECTION = 'section[aria-labelledby="settings-password-title"]';

test.describe('password routes — axe WCAG 2.2 AA (specs 196/202/207)', () => {
	test('login público (sem sessão) não tem violações', async ({ browser }) => {
		test.setTimeout(120_000);
		const context = await browser.newContext();
		try {
			const page = await context.newPage();
			await page.goto('/login');
			await expect(page.getByPlaceholder(t['auth.login.emailPlaceholder'])).toBeVisible();
			await auditAccessibility(page, '/login');
		} finally {
			await context.close();
		}
	});

	// Spec 207: as variantes ?error= são a única superfície de mensagem do login
	// sem auditoria (spec 213). Contexto sem sessão, como o caso público acima.
	test('login com ?error= (sessão expirada e fallback SSO) não tem violações', async ({
		browser
	}) => {
		test.setTimeout(120_000);
		const context = await browser.newContext();
		try {
			const page = await context.newPage();
			const variants = [
				['session_expired', 'error.sessionExpired'],
				['sso_failed', 'error.ssoFailed']
			] as const;
			for (const [code, messageKey] of variants) {
				await page.goto(`/login?error=${code}`);
				await expect(page.getByText(t[messageKey])).toBeVisible();
				await auditAccessibility(page, `/login?error=${code}`);
			}
		} finally {
			await context.close();
		}
	});

	test('página de troca forçada não tem violações (light + dark)', async ({ page }) => {
		test.setTimeout(120_000);
		await page.goto('/login');
		await mergeStoredAuth(page, { hasPendingPasswordChange: true });
		await page.goto('/change-password');
		// CardTitle do design system é div (sem role heading): o campo prova a renderização.
		await expect(page.locator('#currentPassword')).toBeVisible();
		await auditAccessibility(page, '/change-password');
		await enableDarkMode(page);
		await auditAccessibility(page, '/change-password (dark mode)');
	});

	test('seção Senha em settings não tem violações (light + dark)', async ({ page }) => {
		test.setTimeout(120_000);
		reseedAliceSession();
		await page.goto('/login');
		await mergeStoredAuth(page, { authMethod: 'password', organizationId: ACME_ID });
		await page.goto('/settings');
		await expect(
			page.getByRole('heading', { name: t['settings.password.title'], exact: true })
		).toBeVisible();
		await auditAccessibility(page, '/settings (seção Senha)', SETTINGS_SECTION);
		await enableDarkMode(page);
		await auditAccessibility(page, '/settings (seção Senha, dark mode)', SETTINGS_SECTION);
	});
});
