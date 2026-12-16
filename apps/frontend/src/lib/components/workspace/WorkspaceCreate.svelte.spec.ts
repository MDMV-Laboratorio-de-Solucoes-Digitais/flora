import { t } from '$lib/i18n';
import { page } from 'vitest/browser';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import WorkspaceCreate from './WorkspaceCreate.svelte';

const CAPTURES = '__screenshots__/spec228';

function jsonResponse(body: unknown, status: number): Response {
	return Response.json(body, { status });
}

type FetchSpy = { mock: { calls: Array<[unknown, RequestInit?]> } };

function stubFetch(handler: (url: string, init?: RequestInit) => Response): FetchSpy {
	const mock = vi.fn((input: RequestInfo | URL, init?: RequestInit) =>
		handler(String(input), init)
	);
	vi.stubGlobal('fetch', mock);
	return mock;
}

describe('WorkspaceCreate — criar workspace em settings (spec 228)', () => {
	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('cria o workspace, mostra confirmação e limpa o campo', async () => {
		const fetchSpy = stubFetch(() =>
			jsonResponse({ id: 'ws-1', organization_id: 'org-1', name: 'Plataforma' }, 201)
		);
		render(WorkspaceCreate);

		await page.getByPlaceholder(t['common.organizationPlaceholder']).fill('Plataforma');
		await page.getByRole('button', { name: t['workspace.create'], exact: true }).click();
		await vi.waitFor(() => expect(fetchSpy.mock.calls.length).toBeGreaterThan(0));

		const [url, init] = fetchSpy.mock.calls[0];
		expect(String(url)).toContain('/api/v1/workspaces');
		expect(init?.method).toBe('POST');
		expect(JSON.parse(String(init?.body))).toEqual({ name: 'Plataforma' });
		await expect.element(page.getByText('Workspace criado: Plataforma')).toBeInTheDocument();
		const nameInput = document.querySelector<HTMLInputElement>('#workspace-name');
		expect(nameInput?.value).toBe('');
		await page.screenshot({ path: `${CAPTURES}/us2-workspace-success-depois.png` });
	});

	it('mostra a mensagem de falha quando a API recusa a criação', async () => {
		stubFetch(() => jsonResponse({ error: 'forbidden' }, 403));
		render(WorkspaceCreate);

		await page.getByPlaceholder(t['common.organizationPlaceholder']).fill('Plataforma');
		await page.getByRole('button', { name: t['workspace.create'], exact: true }).click();

		await expect.element(page.getByText(t['error.createWorkspace'])).toBeInTheDocument();
		await page.screenshot({ path: `${CAPTURES}/us2-workspace-error-depois.png` });
	});

	it('mantém o botão desabilitado sem nome', async () => {
		render(WorkspaceCreate);
		await expect
			.element(page.getByRole('button', { name: t['workspace.create'], exact: true }))
			.toBeDisabled();
	});
});
