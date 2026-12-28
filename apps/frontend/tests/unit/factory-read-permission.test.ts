import { describe, expect, it } from 'vitest';
import { hasPermission, normalizePermissions } from '$lib/utils/permissions';

describe('factory:read granular permission', () => {
	it('accepts canonical and legacy names and dedupes', () => {
		expect(normalizePermissions(['FactoryRead', 'factory:read', 'org:admin'])).toEqual([
			'factory:read',
			'org:admin'
		]);
		expect(hasPermission(['factory:read'], 'factory:read')).toBe(true);
		expect(hasPermission(['FactoryRead'], 'factory:read')).toBe(true);
		expect(hasPermission(['*'], 'factory:read')).toBe(true);
	});

	it('does not grant factory:read from org:admin alone', () => {
		expect(hasPermission(['org:admin', 'workspace:admin'], 'factory:read')).toBe(false);
	});
});
