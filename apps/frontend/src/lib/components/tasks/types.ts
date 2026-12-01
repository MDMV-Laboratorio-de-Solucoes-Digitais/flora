/** Minimal task shape consumed by the Kanban board (snake_case from the API). */
export type BoardTask = {
	id: string;
	title: string;
	description?: string | null;
	status: string;
	assignee_id?: string | null;
	assignee_name?: string | null;
};

/** Selectable assignee option in the task board and filter. */
export type BoardAssigneeOption = {
	id: string;
	label: string;
};
