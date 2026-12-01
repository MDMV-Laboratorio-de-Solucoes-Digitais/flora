import { describe, it, expect } from 'vitest';
import {
	resolveAssigneeLabel,
	resolveSelectOutcome
} from '../../src/lib/components/tasks/status-patch.svelte';

const UNASSIGNED = 'Sem responsável';
const UNKNOWN = 'Responsável indisponível';
const OPTIONS = [{ id: 'u1', label: 'Alice Admin' }];

describe('resolveAssigneeLabel', () => {
	it('prefers the enriched assignee_name over any local option', () => {
		expect(
			resolveAssigneeLabel(
				{ assignee_id: 'u1', assignee_name: '  Bob Builder  ' },
				OPTIONS,
				UNASSIGNED,
				UNKNOWN
			)
		).toBe('Bob Builder');
	});

	it('falls back to the matching option label when there is no enrichment', () => {
		expect(
			resolveAssigneeLabel({ assignee_id: 'u1', assignee_name: null }, OPTIONS, UNASSIGNED, UNKNOWN)
		).toBe('Alice Admin');
	});

	it('returns the unknown label, never the UUID, when the assignee cannot be resolved', () => {
		const label = resolveAssigneeLabel(
			{ assignee_id: 'ghost-uuid-1234', assignee_name: null },
			OPTIONS,
			UNASSIGNED,
			UNKNOWN
		);
		expect(label).toBe(UNKNOWN);
		expect(label).not.toBe('ghost-uuid-1234');
	});

	it('returns the unassigned label when the task has no assignee_id', () => {
		expect(
			resolveAssigneeLabel({ assignee_id: null, assignee_name: null }, OPTIONS, UNASSIGNED, UNKNOWN)
		).toBe(UNASSIGNED);
	});
});

describe('resolveSelectOutcome', () => {
	it('keeps the attempted value after a successful PATCH', () => {
		expect(resolveSelectOutcome(true, 'Todo', 'InProgress')).toBe('InProgress');
	});

	it('restores the persisted value after a failed PATCH', () => {
		expect(resolveSelectOutcome(false, 'Todo', 'InProgress')).toBe('Todo');
	});
});
