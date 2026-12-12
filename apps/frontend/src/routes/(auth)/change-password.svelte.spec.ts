import { goto } from '$app/navigation';
import { AuthState, authState } from '$lib/state/AuthState.svelte';
import { t } from '$lib/i18n';
import { page } from 'vitest/browser';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import ChangePasswordPage from './change-password/+page.svelte';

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

describe('(auth)/change-password/+page.svelte — troca forçada (spec 192)', () => {
	beforeEach(() => {
		authState.logout();
		localStorage.clear();
		vi.clearAllMocks();
	});

	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('sem sessão, volta para o login', async () => {
		render(ChangePasswordPage);
		await vi.waitFor(() => expect(goto).toHaveBeenCalledWith('/login'));
	});

	it('autenticado mas sem o flag, segue para a seleção de organização', async () => {
		authState.login('jwt-teste', { id: 'user-teste' }, null, false);
		render(ChangePasswordPage);
		await vi.waitFor(() => expect(goto).toHaveBeenCalledWith('/select-org'));
	});

	it('recusa nova senha diferente da confirmação sem chamar a API', async () => {
		const spy = stubFetch(() => Response.json({}, { status: 401 }));
		authState.login('jwt-teste', { id: 'user-teste' }, null, true);
		render(ChangePasswordPage);
		await fillForm(CURRENT, NEXT, 'SenhaOutra@123456');
		await submit();

		await expect.element(page.getByText(t['error.changePasswordMismatch'])).toBeInTheDocument();
		expect(changeCalls(spy)).toHaveLength(0);
	});

	it('recusa nova senha fora da policy sem chamar a API', async () => {
		const spy = stubFetch(() => Response.json({}, { status: 401 }));
		authState.login('jwt-teste', { id: 'user-teste' }, null, true);
		render(ChangePasswordPage);
		await fillForm(CURRENT, 'curta', 'curta');
		await submit();

		await expect.element(page.getByText(t['error.changePasswordPolicy'])).toBeInTheDocument();
		expect(changeCalls(spy)).toHaveLength(0);
	});

	it('recusa nova senha igual à atual sem chamar a API', async () => {
		const spy = stubFetch(() => Response.json({}, { status: 401 }));
		authState.login('jwt-teste', { id: 'user-teste' }, null, true);
		render(ChangePasswordPage);
		await fillForm(CURRENT, CURRENT, CURRENT);
		await submit();

		await expect
			.element(page.getByText(t['error.changePasswordSameAsCurrent']))
			.toBeInTheDocument();
		expect(changeCalls(spy)).toHaveLength(0);
	});

	it('senha atual errada (401) mostra erro pt-BR sem derrubar a sessão', async () => {
		const spy = stubFetch((url) => {
			if (url.includes(CHANGE_PATH))
				return Response.json({ error: 'invalid_credentials' }, { status: 401 });
			return Response.json({}, { status: 200 });
		});
		authState.login('jwt-teste', { id: 'user-teste' }, null, true);
		render(ChangePasswordPage);
		await fillForm('SenhaErrada@12345', NEXT, NEXT);
		await submit();

		await expect.element(page.getByText(t['error.changePasswordCurrentWrong'])).toBeInTheDocument();
		expect(authState.hasPendingPasswordChange).toBe(true);
		expect(authState.isSessionLocked).toBe(false);
		expect(goto).not.toHaveBeenCalled();
		const [url, init] = changeCalls(spy)[0] ?? [];
		expect(String(url)).toContain(CHANGE_PATH);
		expect(init?.method).toBe('POST');
		expect(init?.headers).toMatchObject({ Authorization: 'Bearer jwt-teste' });
		expect(JSON.parse(String(init?.body))).toEqual({
			current_password: 'SenhaErrada@12345',
			new_password: NEXT
		});
	});

	it('401 de sessão (texto puro do extractor) encerra a sessão local e volta ao login expirado', async () => {
		stubFetch((url) => {
			if (url.includes(CHANGE_PATH))
				return new Response('Invalid or expired session', { status: 401 });
			return Response.json({}, { status: 200 });
		});
		authState.login('jwt-teste', { id: 'user-teste' }, null, true);
		render(ChangePasswordPage);
		await fillForm(CURRENT, NEXT, NEXT);
		await submit();

		await vi.waitFor(() => expect(goto).toHaveBeenCalledWith('/login?error=session_expired'));
		expect(authState.token).toBeNull();
		expect(authState.isAuthenticated).toBe(false);
		await expect
			.element(page.getByText(t['error.changePasswordCurrentWrong']))
			.not.toBeInTheDocument();
	});

	it('troca com sucesso limpa o flag persistido e segue para /select-org', async () => {
		stubFetch((url) => {
			if (url.includes(CHANGE_PATH))
				return Response.json({ must_change_password: false }, { status: 200 });
			return Response.json({}, { status: 200 });
		});
		authState.login('jwt-teste', { id: 'user-teste' }, null, true);
		render(ChangePasswordPage);
		await fillForm(CURRENT, NEXT, NEXT);
		await submit();

		await vi.waitFor(() => expect(authState.hasPendingPasswordChange).toBe(false));
		expect(goto).toHaveBeenCalledWith('/select-org');
		const stored = JSON.parse(localStorage.getItem('flora.auth.v1') ?? '{}') as {
			hasPendingPasswordChange?: unknown;
		};
		expect(stored.hasPendingPasswordChange).toBe(false);
	});

	it('o flag sobrevive ao reload (persistência) e o logout o zera', () => {
		authState.login('jwt-teste', { id: 'user-teste' }, null, true);
		expect(new AuthState().hasPendingPasswordChange).toBe(true);
		new AuthState().clearPendingPasswordChange();
		expect(new AuthState().hasPendingPasswordChange).toBe(false);
		authState.login('jwt-teste', { id: 'user-teste' }, null, true);
		authState.logout();
		expect(authState.hasPendingPasswordChange).toBe(false);
	});
});
