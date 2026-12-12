import { goto } from '$app/navigation';
import { AuthState, authState } from '$lib/state/AuthState.svelte';
import { format, t } from '$lib/i18n';
import { page } from 'vitest/browser';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import PasswordChangeSettings from './PasswordChangeSettings.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

const CHANGE_PATH = '/api/v1/auth/change-password';
const CURRENT = 'SenhaAtual@12345';
const NEXT = 'SenhaNova@123456';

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

function changeCalls(spy: FetchSpy): Array<[unknown, RequestInit?]> {
	return spy.mock.calls.filter(([url]) => String(url).includes(CHANGE_PATH));
}

async function fillForm(current: string, next: string, confirm: string) {
	await page.getByPlaceholder(t['auth.changePassword.currentPassword']).fill(current);
	await page.getByPlaceholder(t['auth.changePassword.newPasswordPlaceholder']).fill(next);
	await page.getByPlaceholder(t['auth.changePassword.confirmPasswordPlaceholder']).fill(confirm);
}

async function submit() {
	await page.getByRole('button', { name: t['auth.changePassword.submit'], exact: true }).click();
}

describe('PasswordChangeSettings — troca voluntária em settings (spec 194)', () => {
	beforeEach(() => {
		authState.logout();
		localStorage.clear();
		vi.clearAllMocks();
	});

	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('sessão OIDC não vê a seção de senha', async () => {
		authState.login('jwt-oidc', { id: 'user-teste' }, 'org-teste', false, 'oidc');
		render(PasswordChangeSettings);
		await expect
			.element(page.getByRole('heading', { name: t['settings.password.title'], exact: true }))
			.not.toBeInTheDocument();
	});

	it('sessão legada sem método registrado não vê a seção', async () => {
		authState.login('jwt-legado', { id: 'user-teste' }, 'org-teste', false);
		render(PasswordChangeSettings);
		await expect
			.element(page.getByRole('heading', { name: t['settings.password.title'], exact: true }))
			.not.toBeInTheDocument();
	});

	it('confirmação diferente é recusada no cliente sem chamar a API', async () => {
		const spy = stubFetch(() => Response.json({}, { status: 401 }));
		authState.login('jwt-teste', { id: 'user-teste' }, 'org-teste', false, 'password');
		render(PasswordChangeSettings);
		await fillForm(CURRENT, NEXT, 'SenhaOutra@123456');
		await submit();

		await expect.element(page.getByText(t['error.changePasswordMismatch'])).toBeInTheDocument();
		expect(changeCalls(spy)).toHaveLength(0);
	});

	it('troca com sucesso confirma na página, limpa campos e chama o endpoint com Bearer', async () => {
		const spy = stubFetch((url) => {
			if (url.includes(CHANGE_PATH))
				return Response.json({ must_change_password: false }, { status: 200 });
			return Response.json({}, { status: 200 });
		});
		authState.login('jwt-teste', { id: 'user-teste' }, 'org-teste', false, 'password');
		authState.hasPendingPasswordChange = false;
		render(PasswordChangeSettings);
		await expect
			.element(page.getByRole('heading', { name: t['settings.password.title'], exact: true }))
			.toBeInTheDocument();
		await fillForm(CURRENT, NEXT, NEXT);
		await submit();

		await expect.element(page.getByText(t['settings.passwordChanged'])).toBeInTheDocument();
		const [url, init] = changeCalls(spy)[0] ?? [];
		expect(String(url)).toContain(CHANGE_PATH);
		expect(init?.headers).toMatchObject({ Authorization: 'Bearer jwt-teste' });
		expect(JSON.parse(String(init?.body))).toEqual({
			current_password: CURRENT,
			new_password: NEXT
		});
		const currentInput = (await page
			.getByPlaceholder(t['auth.changePassword.currentPassword'])
			.element()) as HTMLInputElement;
		expect(currentInput.value).toBe('');
	});

	it('401 de sessão (texto puro do extractor) encerra a sessão local e volta ao login expirado', async () => {
		stubFetch((url) => {
			if (url.includes(CHANGE_PATH))
				return new Response('Invalid or expired session', { status: 401 });
			return Response.json({}, { status: 200 });
		});
		authState.login('jwt-teste', { id: 'user-teste' }, 'org-teste', false, 'password');
		render(PasswordChangeSettings);
		await fillForm(CURRENT, NEXT, NEXT);
		await submit();

		await vi.waitFor(() => expect(goto).toHaveBeenCalledWith('/login?error=session_expired'));
		expect(authState.token).toBeNull();
		expect(authState.isAuthenticated).toBe(false);
	});

	it('com revoked_sessions na resposta, a confirmação exibe a contagem', async () => {
		stubFetch((url) => {
			if (url.includes(CHANGE_PATH))
				return Response.json({ must_change_password: false, revoked_sessions: 2 }, { status: 200 });
			return Response.json({}, { status: 200 });
		});
		authState.login('jwt-teste', { id: 'user-teste' }, 'org-teste', false, 'password');
		render(PasswordChangeSettings);
		await fillForm(CURRENT, NEXT, NEXT);
		await submit();

		await expect
			.element(page.getByText(format('settings.passwordChangedWithRevoked', { revoked: 2 })))
			.toBeInTheDocument();
	});

	it('o método persiste no reload, legado lê null e o logout zera', () => {
		authState.login('jwt-teste', { id: 'user-teste' }, null, false, 'password');
		expect(new AuthState().authMethod).toBe('password');
		localStorage.setItem('flora.auth.v1', JSON.stringify({ token: 'jwt-legado' }));
		expect(new AuthState().authMethod).toBeNull();
		authState.login('jwt-teste', { id: 'user-teste' }, null, false, 'oidc');
		authState.logout();
		expect(authState.authMethod).toBeNull();
	});
});
