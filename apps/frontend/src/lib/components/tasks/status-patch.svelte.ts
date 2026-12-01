import { BOARD_STATUSES, type BoardStatus } from './kanban.svelte';
import type { BoardAssigneeOption, BoardTask } from './types';

/**
 * Build the exact JSON body sent by PATCH /api/v1/tasks/{id} when a card moves
 * between columns. Kept pure so the serialization — the feature's central
 * behavior — is verifiable in Vitest's `server` project (the required CI gate),
 * not only by reading the component.
 */
export function statusPatchBody(status: string): { body: string } | null {
	if (!(BOARD_STATUSES as readonly string[]).includes(status)) return null;
	return { body: JSON.stringify({ status: status as BoardStatus }) };
}

/** Build the tri-state PATCH body for assigning or unassigning a task. */
export function assigneePatchBody(assigneeId: string | null): { body: string } {
	const trimmed = assigneeId?.trim() ?? '';
	return { body: JSON.stringify({ assignee_id: trimmed.length > 0 ? trimmed : null }) };
}

/** The endpoint path is derived from the task id, never interpolated from UI text. */
export function statusPatchEndpoint(id: string): string {
	return `/api/v1/tasks/${encodeURIComponent(id)}`;
}

/** The DELETE endpoint path is derived from the task id. */
export function taskDeleteEndpoint(id: string): string {
	return `/api/v1/tasks/${encodeURIComponent(id)}`;
}

/**
 * Resolves a human-readable assignee label from backend enrichment or local member options.
 * When the backend provides an assignee id that neither enrichment nor a matching option can
 * name, returns `unknownLabel` — never the raw UUID — so the UI cannot leak an opaque identifier.
 */
export function resolveAssigneeLabel(
	task: Pick<BoardTask, 'assignee_id' | 'assignee_name'>,
	options: readonly BoardAssigneeOption[],
	unassignedLabel: string,
	unknownLabel: string
): string {
	const enriched = task.assignee_name?.trim();
	if (enriched) return enriched;
	if (!task.assignee_id) return unassignedLabel;
	return options.find((opt) => opt.id === task.assignee_id)?.label ?? unknownLabel;
}

/**
 * Pure helper for the value a `<select>` must show after a PATCH attempt: the attempted
 * value when the request succeeded, the last persisted value when it failed.
 */
export function resolveSelectOutcome(
	isApplied: boolean,
	persisted: string,
	attempted: string
): string {
	return isApplied ? attempted : persisted;
}
