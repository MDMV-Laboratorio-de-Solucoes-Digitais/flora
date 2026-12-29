import { goto } from '$app/navigation';
import { authState } from '$lib/state/AuthState.svelte';
import { format, t, type TranslationKey } from '$lib/i18n';
import { page } from 'vitest/browser';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import SetupPage from './setup/+page.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

const DISCOVERY_PATH = '/api/v1/bootstrap/discovery';
const BOOTSTRAP_PATH = '/api/v1/bootstrap';

type FetchSpy = { mock: { calls: Array<[unknown, RequestInit?]> } };

function stubFetch(
	handler: (url: string, init?: RequestInit) => Response | Promise<Response>
): FetchSpy {
	const mock = vi.fn((input: RequestInfo | URL, init?: RequestInit) =>
		handler(String(input), init)
	);
	vi.stubGlobal('fetch', mock);
	return mock;
}

function jsonResponse(body: unknown, status = 200): Response {
	return Response.json(body, { status });
}

function discoveryFixture(suggested = 'Equipe Exemplo'): Record<string, unknown> {
	return {
		detected: {
			request_origin: 'https://flora.example.test',
			request_host: 'flora.example.test',
			cross_origin: true,
			host_kind: 'domain',
			suggested_organization_name: suggested
		},
		checks: [
			{
				id: 'public_url',
				status: 'needs_attention',
				current: 'http://localhost:3000',
				suggested: 'https://flora.example.test'
			},
			{
				id: 'cors_origin',
				status: 'needs_attention',
				current: null,
				suggested: 'https://flora.example.test'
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
}

function errorMessagePattern(key: TranslationKey): RegExp {
	return new RegExp(t[key].replaceAll(/[.*+?^${}()|[\]\\]/g, String.raw`\$&`), 'i');
}

async function goToStepTwo(): Promise<void> {
	render(SetupPage);
	await expect
		.element(page.getByRole('heading', { level: 1, name: t['setup.step1.title'] }))
		.toBeInTheDocument();
	await page.getByRole('button', { name: t['setup.step1.continue'] }).click();
	await expect
		.element(page.getByRole('heading', { level: 1, name: t['setup.step2.title'] }))
		.toBeInTheDocument();
}

async function fillValidIdentity(): Promise<void> {
	await page.getByPlaceholder(t['auth.setup.adminEmailPlaceholder']).fill('admin@equipe.example');
	await page
		.getByPlaceholder(t['auth.setup.adminPasswordPlaceholder'])
		.fill('SenhaAdministrador@123');
}

describe('(auth)/setup/+page.svelte — primeira configuração guiada', () => {
	beforeEach(() => {
		authState.logout();
		localStorage.clear();
		vi.clearAllMocks();
	});

	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('mostra o ambiente detectado e cria o workspace em três etapas', async () => {
		const fetchSpy = stubFetch((url, init) => {
			if (url.includes(DISCOVERY_PATH)) return jsonResponse(discoveryFixture());
			if (url.endsWith(BOOTSTRAP_PATH) && init?.method === 'POST') {
				return jsonResponse(
					{
						session_token: 'jwt-teste',
						expires_in: 3600,
						user_id: 'user-teste',
						organization_id: 'org-teste',
						workspace_id: 'workspace-teste'
					},
					201
				);
			}
			return jsonResponse({}, 200);
		});

		render(SetupPage);
		await expect
			.element(page.getByRole('heading', { level: 1, name: t['setup.step1.title'] }))
			.toBeInTheDocument();
		await expect
			.element(
				page.getByText(format('setup.domainDetected', { origin: 'https://flora.example.test' }))
			)
			.toBeInTheDocument();
		const emailCheck = document.querySelector<HTMLElement>('[data-testid="setup-check-email"]');
		expect(emailCheck?.dataset.status).toBe('unavailable');
		expect(document.body.textContent).toContain(t['setup.check.email.title']);

		await page.getByRole('button', { name: t['setup.step1.continue'] }).click();
		await expect
			.element(page.getByRole('heading', { level: 1, name: t['setup.step2.title'] }))
			.toBeInTheDocument();
		await expect
			.element(page.getByPlaceholder(t['auth.setup.workspacePlaceholder']))
			.toHaveValue('Equipe Exemplo');
		expect(
			document.querySelector('[data-testid="setup-organization-provenance"]')?.textContent
		).toContain(t['setup.badge.detected']);

		await fillValidIdentity();
		await page.getByRole('button', { name: t['setup.step2.review'] }).click();
		await expect
			.element(page.getByRole('heading', { level: 1, name: t['setup.step3.title'] }))
			.toBeInTheDocument();
		await expect.element(page.getByText('Equipe Exemplo')).toBeInTheDocument();
		await expect.element(page.getByText('admin@equipe.example')).toBeInTheDocument();

		await page.getByRole('button', { name: t['setup.step3.submit'] }).click();

		await vi.waitFor(() => expect(authState.organizationId).toBe('org-teste'));
		expect(authState.isAuthenticated).toBe(true);
		expect(authState.token).toBe('jwt-teste');
		expect(localStorage.getItem('flora.auth.v1')).toContain('jwt-teste');
		expect(goto).toHaveBeenCalledWith('/tasks');

		const bootstrapCall = fetchSpy.mock.calls.find(
			([url, init]) => String(url).endsWith(BOOTSTRAP_PATH) && init?.method === 'POST'
		);
		expect(bootstrapCall).toBeDefined();
		expect(JSON.parse(String(bootstrapCall?.[1]?.body))).toEqual({
			organization_name: 'Equipe Exemplo',
			admin_email: 'admin@equipe.example',
			admin_password: 'SenhaAdministrador@123'
		});
	});

	it('valida a etapa 2 com resumo de erros, inline e estado acessível', async () => {
		stubFetch((url) => {
			return jsonResponse(url.includes(DISCOVERY_PATH) ? discoveryFixture('Flora') : {});
		});

		await goToStepTwo();
		await page.getByPlaceholder(t['auth.setup.workspacePlaceholder']).fill('');
		await page.getByPlaceholder(t['auth.setup.adminEmailPlaceholder']).fill('sem-arroba');
		await page.getByPlaceholder(t['auth.setup.adminPasswordPlaceholder']).fill('curta');
		expect(
			document.querySelector('[data-testid="setup-organization-provenance"]')?.textContent
		).toContain(t['setup.badge.edited']);

		await page.getByRole('button', { name: t['setup.step2.review'] }).click();

		await expect.element(page.getByText(t['setup.errorSummaryTitle'])).toBeInTheDocument();
		const summary = document.querySelector('[data-testid="setup-error-summary"]');
		expect(summary?.getAttribute('role')).toBe('alert');
		expect(summary?.getAttribute('tabindex')).toBe('-1');
		expect(document.body.textContent).toContain(t['error.organizationNameValidation']);
		expect(document.body.textContent).toContain(t['error.adminEmailValidation']);
		expect(document.body.textContent).toContain(t['error.adminPasswordValidation']);
		const emailInput = document.querySelector('#setupAdminEmail');
		expect(emailInput?.getAttribute('aria-invalid')).toBe('true');
		expect(emailInput?.getAttribute('aria-describedby')).toBe(
			'setup-adminEmail-hint setup-adminEmail-error'
		);
		const emailErrorLink = document.querySelector('a[href="#setupAdminEmail"]');
		expect(emailErrorLink).not.toBeNull();
		(emailErrorLink as HTMLAnchorElement).click();
		await vi.waitFor(() => expect(document.activeElement?.id).toBe('setupAdminEmail'));
		const passwordInput = document.querySelector('#setupAdminPassword');
		expect(passwordInput?.getAttribute('aria-invalid')).toBe('true');
		expect(passwordInput?.getAttribute('aria-describedby')).toBe(
			'setupAdminPassword-hint setup-adminPassword-error'
		);
		await expect
			.element(page.getByRole('heading', { level: 1, name: t['setup.step2.title'] }))
			.toBeInTheDocument();
		expect(goto).not.toHaveBeenCalled();
	});

	it('exige copiar ou confirmar a senha gerada antes de revisar', async () => {
		stubFetch((url) => {
			return jsonResponse(url.includes(DISCOVERY_PATH) ? discoveryFixture('Flora') : {});
		});

		await goToStepTwo();
		await page.getByPlaceholder(t['auth.setup.adminEmailPlaceholder']).fill('admin@equipe.example');
		await page.getByRole('button', { name: t['password.generate'] }).click();
		await page.getByRole('button', { name: t['setup.step2.review'] }).click();

		await expect
			.element(page.getByText(t['bootstrap.confirmSavedRequired']).first())
			.toBeInTheDocument();
		await expect
			.element(page.getByRole('heading', { level: 1, name: t['setup.step2.title'] }))
			.toBeInTheDocument();
		const checkbox = document.querySelector('#setup-confirm-saved');
		expect(checkbox).not.toBeNull();
		(checkbox as HTMLInputElement).click();
		await page.getByRole('button', { name: t['setup.step2.review'] }).click();
		await expect
			.element(page.getByRole('heading', { level: 1, name: t['setup.step3.title'] }))
			.toBeInTheDocument();
	});

	it('redireciona para /login quando a instalação já está configurada (410)', async () => {
		stubFetch((url) => {
			const isDiscovery = url.includes(DISCOVERY_PATH);
			return jsonResponse(isDiscovery ? { error: 'setup_completed' } : {}, isDiscovery ? 410 : 200);
		});

		render(SetupPage);

		await vi.waitFor(() => expect(goto).toHaveBeenCalledWith('/login', { replaceState: true }));
		expect(document.querySelector('[data-testid="setup-check-email"]')).toBeNull();
	});

	it('mostra erro de descoberta com tentar novamente até recuperar', async () => {
		let discoveryCalls = 0;
		stubFetch((url) => {
			if (url.includes(DISCOVERY_PATH)) {
				discoveryCalls += 1;
				return discoveryCalls === 1
					? jsonResponse({ error: 'internal' }, 500)
					: jsonResponse(discoveryFixture('Flora'));
			}
			return jsonResponse({});
		});

		render(SetupPage);
		await expect.element(page.getByText(t['setup.loadError'])).toBeInTheDocument();
		await page.getByRole('button', { name: t['setup.retry'] }).click();
		await expect
			.element(page.getByRole('heading', { level: 1, name: t['setup.step1.title'] }))
			.toBeInTheDocument();
		expect(discoveryCalls).toBe(2);
	});

	it('mostra conflito em pt-BR com ação para o login quando o workspace já existe', async () => {
		stubFetch((url, init) => {
			if (url.includes(DISCOVERY_PATH)) return jsonResponse(discoveryFixture('Flora'));
			if (url.endsWith(BOOTSTRAP_PATH) && init?.method === 'POST') {
				return jsonResponse({ error: 'conflict', message: 'bootstrap already completed' }, 409);
			}
			return jsonResponse({});
		});

		await goToStepTwo();
		await fillValidIdentity();
		await page.getByRole('button', { name: t['setup.step2.review'] }).click();
		await expect
			.element(page.getByRole('heading', { level: 1, name: t['setup.step3.title'] }))
			.toBeInTheDocument();
		await page.getByRole('button', { name: t['setup.step3.submit'] }).click();

		await expect.element(page.getByText(errorMessagePattern('error.conflict'))).toBeInTheDocument();
		await expect
			.element(page.getByRole('button', { name: t['setup.conflictAction'] }))
			.toBeInTheDocument();
		expect(authState.isAuthenticated).toBe(false);
		expect(goto).not.toHaveBeenCalledWith('/tasks');
	});

	it('explica em pt-BR a senha rejeitada pelo servidor no bootstrap', async () => {
		stubFetch((url, init) => {
			if (url.includes(DISCOVERY_PATH)) return jsonResponse(discoveryFixture('Flora'));
			if (url.endsWith(BOOTSTRAP_PATH) && init?.method === 'POST') {
				return jsonResponse({ error: 'validation', field: 'admin_password' }, 422);
			}
			return jsonResponse({});
		});

		await goToStepTwo();
		await fillValidIdentity();
		await page.getByRole('button', { name: t['setup.step2.review'] }).click();
		await expect
			.element(page.getByRole('heading', { level: 1, name: t['setup.step3.title'] }))
			.toBeInTheDocument();
		await page.getByRole('button', { name: t['setup.step3.submit'] }).click();

		await expect
			.element(page.getByText(errorMessagePattern('error.adminPasswordValidation')))
			.toBeInTheDocument();
		expect(authState.isAuthenticated).toBe(false);
	});
});
