import { t } from '$lib/i18n';
import { page, userEvent } from 'vitest/browser';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import OrganizationManager from './OrganizationManager.svelte';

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

describe('OrganizationManager — criar organização em settings (spec 228)', () => {
	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('deriva o slug do nome, envia {name, slug} e mostra sucesso', async () => {
		const fetchSpy = stubFetch(() =>
			jsonResponse({ id: 'org-1', name: 'Acme Corp', slug: 'acme-corp' }, 201)
		);
		render(OrganizationManager);

		await page.getByPlaceholder(t['common.organizationPlaceholder']).fill('Acme Corp');
		const slugInput = document.querySelector<HTMLInputElement>('#org-slug');
		expect(slugInput?.value).toBe('acme-corp');

		await page.getByRole('button', { name: t['org.create'], exact: true }).click();
		await vi.waitFor(() => expect(fetchSpy.mock.calls.length).toBeGreaterThan(0));

		const [url, init] = fetchSpy.mock.calls[0];
		expect(String(url)).toContain('/api/v1/organizations');
		expect(init?.method).toBe('POST');
		expect(JSON.parse(String(init?.body))).toEqual({ name: 'Acme Corp', slug: 'acme-corp' });
		await expect.element(page.getByText('Organização criada: Acme Corp')).toBeInTheDocument();
		const nameAfter = document.querySelector<HTMLInputElement>('#org-name');
		const slugAfter = document.querySelector<HTMLInputElement>('#org-slug');
		expect(nameAfter?.value).toBe('');
		expect(slugAfter?.value).toBe('');
		await page.screenshot({ path: `${CAPTURES}/us1-org-success-depois.png` });
	});

	it('mostra a mensagem traduzida quando a API rejeita o pedido', async () => {
		stubFetch(() => jsonResponse({ error: 'validation_error' }, 422));
		render(OrganizationManager);

		await page.getByPlaceholder(t['common.organizationPlaceholder']).fill('Acme');
		await page.getByRole('button', { name: t['org.create'], exact: true }).click();

		await expect.element(page.getByText(t['error.validation'])).toBeInTheDocument();
		await page.screenshot({ path: `${CAPTURES}/us1-org-error-depois.png` });
	});

	it('mantém o botão desabilitado sem nome ou slug', async () => {
		render(OrganizationManager);
		await expect
			.element(page.getByRole('button', { name: t['org.create'], exact: true }))
			.toBeDisabled();
	});

	it('mantém o botão desabilitado com nome preenchido e slug vazio', async () => {
		render(OrganizationManager);
		await page.getByPlaceholder(t['common.organizationPlaceholder']).fill('Acme');
		const slugInput = document.querySelector<HTMLInputElement>('#org-slug');
		expect(slugInput).not.toBeNull();
		if (slugInput) await userEvent.clear(slugInput);
		await expect
			.element(page.getByRole('button', { name: t['org.create'], exact: true }))
			.toBeDisabled();
	});
});
