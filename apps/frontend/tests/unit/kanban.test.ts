import { describe, it, expect } from 'vitest';
import {
	groupByStatus,
	isValidMove,
	BOARD_STATUSES
} from '../../src/lib/components/tasks/kanban.svelte';
import {
	assigneePatchBody,
	resolveAssigneeLabel,
	statusPatchBody,
	statusPatchEndpoint,
	taskDeleteEndpoint
} from '../../src/lib/components/tasks/status-patch.svelte';
import type { BoardTask } from '../../src/lib/components/tasks/types';

function task(id: string, status: string): BoardTask {
	return { id, title: `Task ${id}`, status };
}

describe('kanban grouping', () => {
	it('exposes the three canonical backend statuses in order', () => {
		expect([...BOARD_STATUSES]).toEqual(['Todo', 'InProgress', 'Done']);
	});

	it('groups tasks into their canonical column', () => {
		const tasks = [task('a', 'Todo'), task('b', 'InProgress'), task('c', 'Todo')];
		const cols = groupByStatus(tasks);
		expect(cols.map((col) => [col.status, col.items.map((t) => t.id)])).toEqual([
			['Todo', ['a', 'c']],
			['InProgress', ['b']],
			['Done', []]
		]);
	});

	it('omits tasks with unknown status (e.g. Archived)', () => {
		const cols = groupByStatus([task('a', 'Todo'), task('z', 'Archived')]);
		expect(cols.flatMap((col) => col.items.map((t) => t.id))).toEqual(['a']);
	});

	it('returns empty columns for no tasks', () => {
		expect(groupByStatus([]).every((col) => col.items.length === 0)).toBe(true);
	});
});

describe('isValidMove', () => {
	it('accepts moves between two distinct known columns', () => {
		expect(isValidMove('Todo', 'InProgress')).toBe(true);
		expect(isValidMove('Done', 'Todo')).toBe(true);
	});

	it('rejects same-column, null, and unknown statuses', () => {
		expect(isValidMove('Todo', 'Todo')).toBe(false);
		expect(isValidMove(null, 'Todo')).toBe(false);
		expect(isValidMove('Todo', null)).toBe(false);
		expect(isValidMove('Todo', 'Archived')).toBe(false);
		expect(isValidMove('Archived', 'Done')).toBe(false);
	});
});

describe('status PATCH serialization (real changeStatus path)', () => {
	it('builds the exact body the backend accepts for each canonical status', () => {
		expect(statusPatchBody('Todo')?.body).toBe('{"status":"Todo"}');
		expect(statusPatchBody('InProgress')?.body).toBe('{"status":"InProgress"}');
		expect(statusPatchBody('Done')?.body).toBe('{"status":"Done"}');
	});

	it('refuses non-canonical statuses instead of sending them', () => {
		expect(statusPatchBody('TODO')).toBeNull();
		expect(statusPatchBody('Archived')).toBeNull();
		expect(statusPatchBody('')).toBeNull();
	});

	it('encodes the task id in the endpoint path', () => {
		expect(statusPatchEndpoint('01a1e75b-1234')).toBe('/api/v1/tasks/01a1e75b-1234');
		expect(statusPatchEndpoint('a/b')).toBe('/api/v1/tasks/a%2Fb');
	});
});

describe('assignee PATCH, DELETE endpoint, and assignee label resolution', () => {
	it('serializes tri-state assignee_id for unassign and assign', () => {
		expect(assigneePatchBody(null).body).toBe('{"assignee_id":null}');
		expect(assigneePatchBody('').body).toBe('{"assignee_id":null}');
		expect(assigneePatchBody('  ').body).toBe('{"assignee_id":null}');
		expect(assigneePatchBody('user-123').body).toBe('{"assignee_id":"user-123"}');
	});

	it('encodes the task id in the DELETE endpoint', () => {
		expect(taskDeleteEndpoint('01a1e75b-1234')).toBe('/api/v1/tasks/01a1e75b-1234');
		expect(taskDeleteEndpoint('a/b')).toBe('/api/v1/tasks/a%2Fb');
	});

	it('resolves assignee label from assignee_name, options, or unassigned fallback', () => {
		const options = [{ id: 'u1', label: 'Alice Admin' }];
		expect(
			resolveAssigneeLabel(
				{ id: '1', title: 'T', status: 'Todo', assignee_id: 'u2', assignee_name: 'Bob Builder' },
				options,
				'Sem responsável',
				'Responsável indisponível'
			)
		).toBe('Bob Builder');
		expect(
			resolveAssigneeLabel(
				{ id: '2', title: 'T', status: 'Todo', assignee_id: 'u1', assignee_name: null },
				options,
				'Sem responsável',
				'Responsável indisponível'
			)
		).toBe('Alice Admin');
		expect(
			resolveAssigneeLabel(
				{ id: '3', title: 'T', status: 'Todo', assignee_id: null, assignee_name: null },
				options,
				'Sem responsável',
				'Responsável indisponível'
			)
		).toBe('Sem responsável');
	});
});
