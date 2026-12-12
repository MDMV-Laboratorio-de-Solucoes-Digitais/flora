/**
 * Injects the picker-selected assignee into JSON import items that do not
 * declare one (spec 205). Items already carrying `assignee_id` — including
 * an explicit `null` — are preserved verbatim; an empty selection returns
 * the items untouched. The backend (spec 204) remains the authorization
 * authority for the resulting assignee.
 */
export function withImportAssignee(items: unknown[], assigneeId: string): unknown[] {
	if (!assigneeId) return items;
	return items.map((item) => {
		if (
			item !== null &&
			typeof item === 'object' &&
			!Array.isArray(item) &&
			!('assignee_id' in item)
		) {
			return { ...(item as Record<string, unknown>), assignee_id: assigneeId };
		}
		return item;
	});
}
