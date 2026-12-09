/**
 * Returns the id to auto-select after login (cycle 188): only when the user
 * belongs to exactly one organization. Selection itself still goes through
 * `POST /auth/select-organization`, which revalidates membership server-side.
 */
export function autoSelectOrganizationId(
	organizations: ReadonlyArray<{ id: string }>
): string | null {
	return organizations.length === 1 ? organizations[0].id : null;
}
