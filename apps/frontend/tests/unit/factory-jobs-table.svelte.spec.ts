import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import JobsBoard from '../../src/lib/components/factory/JobsBoard.svelte';
import JobsTable from '../../src/lib/components/factory/JobsTable.svelte';
import ApprovalChecklist from '../../src/lib/components/factory/ApprovalChecklist.svelte';
import { parseFactoryJobs, type FactoryJobsResponse } from '$lib/types/factoryJobs';

function fixture(name: string): FactoryJobsResponse {
	const raw = JSON.parse(
		readFileSync(new URL(`../fixtures/factory-jobs/${name}.json`, import.meta.url), 'utf8')
	) as unknown;
	return parseFactoryJobs(raw);
}

describe('factory jobs table and board (SSR)', () => {
	it('renders semantic table rows, links, checklist and media preview trigger', () => {
		const ok = fixture('ok');
		const { body } = render(JobsTable, {
			props: { items: ok.items, generatedAt: ok.generated_at }
		});
		expect(body).toContain('<table');
		expect(body).toContain('scope="col"');
		expect(body).toContain('run-1');
		expect(body).toContain('PR');
		expect(body).toContain('Apto para aprovação');
		expect(body).toContain('N/A — sem superfície de usuário');
		expect(body).toContain('Prévia da mídia');
	});

	it('renders stale/unknown labels and board WIP columns', () => {
		const stale = fixture('stale');
		const table = render(JobsTable, {
			props: { items: stale.items, generatedAt: stale.generated_at }
		}).body;
		expect(table).toContain('Desconhecido');
		expect(table).toContain('Stale');

		const board = render(JobsBoard, {
			props: { items: stale.items, generatedAt: stale.generated_at }
		}).body;
		expect(board).toContain('data-testid="factory-board"');
		expect(board).toContain('Em andamento');
		expect(board).toContain('Precisam de atenção');
		expect(board).toContain('Nenhum job nesta fila.');
		expect(board).toContain('WIP 0');
	});

	it('renders missing checklist as not approvable', () => {
		const { body } = render(ApprovalChecklist, { props: { checklist: [] } });
		expect(body).toContain('Checklist ausente — não apto.');
		expect(body).toContain('Não apto para aprovação');
	});
});
