/** Builds the task-list endpoint for the workspace and optional assignee filter in scope. */
export function tasksEndpoint(
	workspaceId: string | null,
	assigneeId: string | null = null
): string {
	const queryParts: string[] = [];
	if (workspaceId) {
		queryParts.push(`workspace_id=${encodeURIComponent(workspaceId)}`);
	}
	if (assigneeId) {
		queryParts.push(`assignee_id=${encodeURIComponent(assigneeId)}`);
	}
	return queryParts.length > 0 ? `/api/v1/tasks?${queryParts.join('&')}` : '/api/v1/tasks';
}
