import { describe, expect, it } from 'vitest';
import { hasPermission, normalizePermissions, toMyPermissions } from './permissions';

describe('normalizePermissions', () => {
	it('maps legacy PascalCase aliases to canonical names', () => {
		expect(normalizePermissions(['TaskWrite', 'OrganizationRead'])).toEqual([
			'task:write',
			'org:read'
		]);
	});

	it('drops non-strings and dedupes', () => {
		expect(normalizePermissions(['task:write', 42, null, 'task:write', 'TaskWrite'])).toEqual([
			'task:write'
		]);
	});

	it('returns [] for non-arrays', () => {
		expect(normalizePermissions('task:write')).toEqual([]);
		expect(normalizePermissions(undefined)).toEqual([]);
	});
});

describe('hasPermission', () => {
	it('grants on canonical match', () => {
		expect(hasPermission(['task:write'], 'task:write')).toBe(true);
		expect(hasPermission(['task:write'], 'task:delete')).toBe(false);
	});

	it('grants everything on wildcard', () => {
		expect(hasPermission(['*'], 'task:delete')).toBe(true);
	});

	it('tolerates legacy names on either side', () => {
		expect(hasPermission(['TaskWrite'], 'task:write')).toBe(true);
		expect(hasPermission(['task:write'], 'task:write')).toBe(true);
	});

	it('fails closed on empty grants', () => {
		expect(hasPermission([], 'org:admin')).toBe(false);
	});
});

describe('toMyPermissions', () => {
	it('normalizes and flags wildcards', () => {
		const mine = toMyPermissions({
			role_id: 'r1',
			role_name: 'Member',
			permissions: ['TaskWrite']
		});
		expect(mine).toEqual({
			roleId: 'r1',
			roleName: 'Member',
			permissions: ['task:write'],
			isWildcard: false
		});
		expect(
			toMyPermissions({ role_id: 'r2', role_name: 'Owner', permissions: ['*'] }).isWildcard
		).toBe(true);
	});
});
