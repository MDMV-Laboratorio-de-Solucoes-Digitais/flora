import { describe, it, expect } from 'vitest';
import { withImportAssignee } from '../../src/lib/components/tasks/import-assignee';

const ALICE = '22222222-2222-2222-2222-222222222222';

describe('withImportAssignee', () => {
	it('returns the items untouched when no assignee is selected', () => {
		const items = [{ title: 'a' }, { title: 'b', assignee_id: null }];
		expect(withImportAssignee(items, '')).toBe(items);
	});

	it('injects the selected assignee only where the key is absent', () => {
		const items = [
			{ title: 'sem responsavel' },
			{ title: 'explicito', assignee_id: '33333333-3333-3333-3333-333333333333' },
			{ title: 'nulo explicito', assignee_id: null }
		];
		expect(withImportAssignee(items, ALICE)).toEqual([
			{ title: 'sem responsavel', assignee_id: ALICE },
			{ title: 'explicito', assignee_id: '33333333-3333-3333-3333-333333333333' },
			{ title: 'nulo explicito', assignee_id: null }
		]);
	});

	it('does not mutate the source items', () => {
		const items = [{ title: 'a' }];
		withImportAssignee(items, ALICE);
		expect(items).toEqual([{ title: 'a' }]);
	});

	it('leaves non-object items untouched', () => {
		expect(withImportAssignee(['texto', 42, null, ['nested']], ALICE)).toEqual([
			'texto',
			42,
			null,
			['nested']
		]);
	});
});
