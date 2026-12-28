import { page, userEvent } from 'vitest/browser';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import MediaPreview from './MediaPreview.svelte';

const media = [
	{
		url: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='240' height='120'%3E%3Crect width='240' height='120' fill='%230077B6'/%3E%3C/svg%3E",
		alt: 'Prévia azul da entrega',
		caption: 'Prévia de mídia do job approve-1'
	}
];

describe('MediaPreview.svelte', () => {
	it('abre por teclado/toque com alt e legenda e fecha com Escape', async () => {
		render(MediaPreview, { media, itemId: 'job-1' });
		const trigger = page.getByRole('button', {
			name: 'Abrir prévia da mídia: Prévia de mídia do job approve-1'
		});
		await expect.element(trigger).toBeVisible();
		await trigger.click();
		await expect.element(page.getByRole('dialog')).toBeInTheDocument();
		await expect
			.element(page.getByRole('img', { name: 'Prévia azul da entrega' }))
			.toBeInTheDocument();
		await expect.element(page.getByText('Prévia de mídia do job approve-1')).toBeInTheDocument();
		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
	});
});
