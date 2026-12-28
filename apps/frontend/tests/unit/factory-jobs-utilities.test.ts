import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { FactoryJobsResponse } from '$lib/types/factoryJobs';
import {
	FACTORY_MEDIA_NA_LINE,
	countItemsByQueue,
	displayChecklistLabel,
	filterFactoryItems,
	formatFactoryAge,
	formatFactoryTimestamp,
	factoryStates,
	isChecklistApprovable,
	isItemStale,
	isItemUnknown,
	orderFactoryItems,
	paginateFactoryItems,
	parseFactoryView,
	safeExternalHref,
	serializeFactoryView
} from '$lib/utils/factoryJobs';
import { parseFactoryJobs } from '$lib/types/factoryJobs';

function fixture(name: string): FactoryJobsResponse {
	const raw = JSON.parse(
		readFileSync(new URL(`../fixtures/factory-jobs/${name}.json`, import.meta.url), 'utf8')
	) as unknown;
	return parseFactoryJobs(raw);
}

describe('factory-jobs utilities', () => {
	const ok = fixture('ok');
	const stale = fixture('stale');

	it('orders by risk, then age, then id', () => {
		const ordered = orderFactoryItems(ok.items);
		expect(ordered.map((item) => item.id).slice(0, 2)).toEqual(['attention-1', 'approve-1']);
		expect(ordered.map((item) => item.id).at(-1)).toBe('delivery-1');
	});

	it('filters by queue, state and free-text query', () => {
		expect(filterFactoryItems(ok.items, { queue: 'running', state: '', query: '' })).toHaveLength(
			2
		);
		expect(
			filterFactoryItems(ok.items, { queue: 'all', state: 'waiting_swe', query: '' })
		).toHaveLength(1);
		expect(
			filterFactoryItems(ok.items, { queue: 'all', state: '', query: 'run:41' }).map(
				(item) => item.id
			)
		).toEqual(['run-1']);
	});

	it('keeps unknown/stale labels fail-closed and checklist approval strict', () => {
		const staleItem = stale.items[0];
		expect(isItemUnknown(staleItem)).toBe(true);
		expect(isItemStale(staleItem)).toBe(true);
		const incomplete = stale.items[1];
		expect(isChecklistApprovable(incomplete.checklist)).toBe(false);
		expect(isChecklistApprovable([])).toBe(false);
		expect(
			isChecklistApprovable([
				{ id: 'work-complete', label: 'x', result: 'na', anchor: null },
				{ id: 'media', label: 'y', result: 'na', anchor: null }
			])
		).toBe(false);
		expect(
			isChecklistApprovable([
				{ id: 'work-complete', label: 'x', result: 'pass', anchor: null },
				{ id: 'media', label: 'y', result: 'na', anchor: null }
			])
		).toBe(true);
		const approval = ok.items.find((item) => item.id === 'approve-1');
		expect(approval && isChecklistApprovable(approval.checklist)).toBe(true);
		expect(
			displayChecklistLabel({
				id: 'media',
				label: 'outro rótulo',
				result: 'na',
				anchor: null
			})
		).toBe(FACTORY_MEDIA_NA_LINE);
	});

	it('derives counts and sorted states', () => {
		expect(countItemsByQueue(ok.items)).toEqual({
			running: 2,
			awaiting_approval: 1,
			needs_attention: 1,
			ready_for_delivery: 1
		});
		expect(factoryStates(ok.items)).toEqual([
			'claimed',
			'delivered',
			'queued',
			'stale_claim',
			'waiting_swe'
		]);
	});

	it('formats deterministic timestamps and ages', () => {
		expect(formatFactoryTimestamp('2026-12-19T12:00:00Z')).toBe('19/12/2026 12:00 UTC');
		expect(formatFactoryTimestamp(null)).toBe('Desconhecido');
		expect(formatFactoryAge('2026-12-19T11:30:00Z', '2026-12-19T12:00:00Z')).toBe('há 30 min');
		expect(formatFactoryAge(null, '2026-12-19T12:00:00Z')).toBe('Desconhecido');
	});

	it('round-trips URL state and rejects unsafe hrefs', () => {
		const view = {
			view: 'board' as const,
			queue: 'needs_attention' as const,
			state: 'stale_claim',
			query: 'pr 1003',
			selectedId: 'attention-1',
			page: 2
		};
		const query = serializeFactoryView(view);
		expect(parseFactoryView(query)).toEqual(view);
		expect(parseFactoryView('view=bad&queue=bad&page=0')).toEqual({
			view: 'table',
			queue: 'all',
			state: '',
			query: '',
			selectedId: null,
			page: 1
		});
		expect(safeExternalHref('https://example.test/pr/1')).toBe('https://example.test/pr/1');
		expect(safeExternalHref('/factory')).toBe('/factory');
		expect(safeExternalHref('javascript:alert(1)')).toBeNull();
	});

	it('paginates deterministically', () => {
		const items = ok.items;
		const first = paginateFactoryItems(items, 1, 2);
		expect(first.items.map((item) => item.id)).toEqual(['run-1', 'run-2']);
		expect(first.pageCount).toBe(3);
		expect(paginateFactoryItems(items, 99, 2).page).toBe(3);
	});
});
