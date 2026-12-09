import { describe, expect, it } from 'vitest';
import { autoSelectOrganizationId } from '$lib/utils/organizations';

describe('autoSelectOrganizationId (188)', () => {
	it('returns null when the user has no organization', () => {
		expect(autoSelectOrganizationId([])).toBeNull();
	});

	it('returns the only organization id when there is exactly one', () => {
		expect(autoSelectOrganizationId([{ id: 'org-1' }])).toBe('org-1');
	});

	it('returns null when the user has more than one organization', () => {
		expect(autoSelectOrganizationId([{ id: 'org-1' }, { id: 'org-2' }])).toBeNull();
	});
});
