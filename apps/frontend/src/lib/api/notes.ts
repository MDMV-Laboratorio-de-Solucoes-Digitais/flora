import { ApiClient } from './client';

export interface Note {
	id: string;
	workspaceId: string;
	authorId: string;
	title: string;
	content: string;
	createdAt: string;
	updatedAt: string;
}

interface ApiNote {
	id: string;
	workspace_id: string;
	author_id: string;
	title: string;
	content: string;
	created_at: string;
	updated_at: string;
}

function toNote(api: ApiNote): Note {
	return {
		id: api.id,
		workspaceId: api.workspace_id,
		authorId: api.author_id,
		title: api.title,
		content: api.content,
		createdAt: api.created_at,
		updatedAt: api.updated_at
	};
}

export async function listNotes(workspaceId: string): Promise<Note[]> {
	const notes = await ApiClient.request<ApiNote[]>(
		`/api/v1/notes?workspace_id=${encodeURIComponent(workspaceId)}`
	);
	return notes.map((note) => toNote(note));
}

export async function createNote(
	workspaceId: string,
	title: string,
	content: string
): Promise<Note> {
	const note = await ApiClient.request<ApiNote>('/api/v1/notes', {
		method: 'POST',
		body: JSON.stringify({ workspace_id: workspaceId, title, content })
	});
	return toNote(note);
}

export async function updateNote(id: string, title: string, content: string): Promise<Note> {
	const note = await ApiClient.request<ApiNote>(`/api/v1/notes/${encodeURIComponent(id)}`, {
		method: 'PATCH',
		body: JSON.stringify({ title, content })
	});
	return toNote(note);
}

export async function deleteNote(id: string): Promise<void> {
	await ApiClient.request<void>(`/api/v1/notes/${encodeURIComponent(id)}`, { method: 'DELETE' });
}
