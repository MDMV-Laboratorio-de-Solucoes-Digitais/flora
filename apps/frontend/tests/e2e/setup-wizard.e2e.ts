import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { format, t } from '../../src/lib/i18n';
import { WCAG_22_AA_TAGS, summarizeWcagAudit } from '../../src/lib/utils/a11yAudit';

const DISCOVERY = {
	detected: {
		request_origin: 'http://127.0.0.1:4173',
		request_host: '127.0.0.1:4173',
		cross_origin: true,
		host_kind: 'local',
		suggested_organization_name: 'Equipe Exemplo'
	},
	checks: [
		{
			id: 'public_url',
			status: 'needs_attention',
			current: 'http://localhost:3000',
			suggested: 'http://127.0.0.1:4173'
		},
		{
			id: 'cors_origin',
			status: 'needs_attention',
			current: null,
			suggested: 'http://127.0.0.1:4173'
		},
		{ id: 'local_password_login', status: 'ok', current: 'enabled', suggested: null },
		{ id: 'oidc', status: 'optional', current: null, suggested: null },
		{ id: 'database', status: 'ok', current: null, suggested: null },
		{ id: 'storage', status: 'ok', current: 'local', suggested: null },
		{ id: 'search', status: 'optional', current: 'postgres', suggested: null },
		{ id: 'realtime', status: 'optional', current: 'in_process', suggested: null },
		{ id: 'hitl', status: 'optional', current: null, suggested: null },
		{ id: 'email', status: 'unavailable', current: null, suggested: null }
	]
};

async function mockSetupApi(page: Page, options: { discoveryStatus?: number } = {}): Promise<void> {
	await page.route('**/api/**', async (route) => {
		const request = route.request();
		const url = new URL(request.url());
		const reply = async (body: unknown, status = 200) => {
			await route.fulfill({
				status,
				contentType: 'application/json',
				body: JSON.stringify(body)
			});
		};
		if (url.pathname === '/api/v1/bootstrap/discovery') {
			if (options.discoveryStatus === 410) {
				await reply({ error: 'setup_completed', message: 'installation already configured' }, 410);
				return;
			}
			if (options.discoveryStatus === 500) {
				await reply({ error: 'internal' }, 500);
				return;
			}
			await reply(DISCOVERY);
			return;
		}
		if (url.pathname === '/api/v1/bootstrap/status') {
			await reply({ available: false });
			return;
		}
		if (url.pathname === '/api/v1/bootstrap' && request.method() === 'POST') {
			await reply(
				{
					session_token: 'jwt-e2e-setup',
					expires_in: 3600,
					user_id: 'user-e2e',
					organization_id: '11111111-1111-1111-1111-111111111111',
					workspace_id: '88888888-8888-8888-8888-888888888888'
				},
				201
			);
			return;
		}
		if (url.pathname === '/api/v1/roles/me') {
			await reply({ role_id: 'r-admin', role_name: 'Admin', permissions: ['*'] });
			return;
		}
		if (url.pathname === '/api/v1/workspaces') {
			await reply([{ id: '88888888-8888-8888-8888-888888888888', name: 'Main Workspace' }]);
			return;
		}
		if (url.pathname === '/api/v1/tasks' || url.pathname === '/api/v1/roles/members') {
			await reply([]);
			return;
		}
		if (url.pathname === '/api/v1/dms/unread-count') {
			await reply({ unread_count: 0 });
			return;
		}
		await reply({});
	});
}

test.describe('first-run setup wizard', () => {
	test.use({ viewport: { width: 1400, height: 900 } });

	test('stepped flow shows discovery, creates workspace and passes WCAG 2.2 AA', async ({
		page
	}) => {
		test.setTimeout(120_000);
		await mockSetupApi(page);
		await page.goto('/setup');

		await expect(
			page.getByRole('heading', { name: t['setup.step1.title'], level: 1 })
		).toBeVisible();
		await expect(page.locator('[data-testid="setup-check-email"]')).toHaveAttribute(
			'data-status',
			'unavailable'
		);
		await expect(
			page.getByText(format('setup.domainDetected', { origin: 'http://127.0.0.1:4173' }))
		).toBeVisible();
		await expect(page.getByText(t['setup.snippetLabel']).first()).toBeVisible();

		let axe = await new AxeBuilder({ page }).withTags([...WCAG_22_AA_TAGS]).analyze();
		let audit = summarizeWcagAudit('/setup (etapa 1)', axe.violations);
		process.stdout.write(`${audit.summary}\n`);
		expect(audit.findings, audit.summary).toEqual([]);

		await page.getByRole('button', { name: t['setup.step1.continue'] }).click();
		await expect(
			page.getByRole('heading', { name: t['setup.step2.title'], level: 1 })
		).toBeVisible();
		await expect(page.getByPlaceholder(t['auth.setup.workspacePlaceholder'])).toHaveValue(
			'Equipe Exemplo'
		);
		axe = await new AxeBuilder({ page }).withTags([...WCAG_22_AA_TAGS]).analyze();
		audit = summarizeWcagAudit('/setup (etapa 2)', axe.violations);
		process.stdout.write(`${audit.summary}\n`);
		expect(audit.findings, audit.summary).toEqual([]);

		await page.getByPlaceholder(t['auth.setup.adminEmailPlaceholder']).fill('admin@equipe.example');
		await page
			.getByPlaceholder(t['auth.setup.adminPasswordPlaceholder'])
			.fill('SenhaAdministrador@123');
		await page.getByRole('button', { name: t['setup.step2.review'] }).click();
		await expect(
			page.getByRole('heading', { name: t['setup.step3.title'], level: 1 })
		).toBeVisible();
		await expect(page.getByText('Equipe Exemplo')).toBeVisible();
		axe = await new AxeBuilder({ page }).withTags([...WCAG_22_AA_TAGS]).analyze();
		audit = summarizeWcagAudit('/setup (etapa 3)', axe.violations);
		process.stdout.write(`${audit.summary}\n`);
		expect(audit.findings, audit.summary).toEqual([]);

		await page.getByRole('button', { name: t['setup.step3.submit'] }).click();
		await expect(page).toHaveURL(/\/tasks$/);
		await expect(page.getByRole('heading', { name: t['tasks.title'], level: 1 })).toBeVisible();
	});

	test('validation error summary links focus fields, meet target size and are axe clean', async ({
		page
	}) => {
		await mockSetupApi(page);
		await page.goto('/setup');
		await expect(
			page.getByRole('heading', { name: t['setup.step1.title'], level: 1 })
		).toBeVisible();
		await page.getByRole('button', { name: t['setup.step1.continue'] }).click();
		await expect(
			page.getByRole('heading', { name: t['setup.step2.title'], level: 1 })
		).toBeVisible();
		await page.getByPlaceholder(t['auth.setup.workspacePlaceholder']).fill('');
		await page.getByPlaceholder(t['auth.setup.adminEmailPlaceholder']).fill('sem-arroba');
		await page.getByPlaceholder(t['auth.setup.adminPasswordPlaceholder']).fill('curta');
		await page.getByRole('button', { name: t['setup.step2.review'] }).click();
		await expect(page.getByText(t['setup.errorSummaryTitle'])).toBeVisible();

		const emailLink = page.locator('a[href="#setupAdminEmail"]');
		const box = await emailLink.boundingBox();
		expect(box?.height ?? 0).toBeGreaterThanOrEqual(24);
		await emailLink.click();
		await expect(page.locator('#setupAdminEmail')).toBeFocused();

		const axe = await new AxeBuilder({ page }).withTags([...WCAG_22_AA_TAGS]).analyze();
		const audit = summarizeWcagAudit('/setup (erro de validação)', axe.violations);
		process.stdout.write(`${audit.summary}\n`);
		expect(audit.findings, audit.summary).toEqual([]);
	});

	test('already-configured installation redirects to login', async ({ page }) => {
		await mockSetupApi(page, { discoveryStatus: 410 });
		await page.goto('/setup');
		await expect(page).toHaveURL(/\/login$/);
		await expect(page.getByPlaceholder(t['auth.login.passwordPlaceholder'])).toBeVisible();
	});

	test('empty installation landing root redirects to setup', async ({ page }) => {
		await page.route('**/api/**', async (route) => {
			const url = new URL(route.request().url());
			if (url.pathname === '/api/v1/bootstrap/status') {
				await route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({ available: true })
				});
				return;
			}
			if (url.pathname === '/api/v1/bootstrap/discovery') {
				await route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify(DISCOVERY)
				});
				return;
			}
			await route.fulfill({ status: 200, contentType: 'application/json', body: '{}' });
		});
		await page.goto('/');
		await expect(page).toHaveURL(/\/setup$/);
		await expect(
			page.getByRole('heading', { name: t['setup.step1.title'], level: 1 })
		).toBeVisible();
	});
});
