import { ApiError } from './client';
import { authState } from '$lib/state/AuthState.svelte';
import { parseFactoryJobs, type FactoryJobsResponse } from '$lib/types/factoryJobs';

async function responseError(response: Response): Promise<{ code: string; message: string }> {
	let code = 'factory_unavailable';
	let message = `Factory API error ${response.status}`;
	try {
		const body = (await response.json()) as { error?: unknown; message?: unknown };
		if (typeof body.error === 'string' && body.error) code = body.error;
		if (typeof body.message === 'string' && body.message) message = body.message;
	} catch {
		// Keep the sanitized fallback; never surface raw upstream text.
	}
	return { code, message };
}

/** Same-origin call to the SvelteKit proxy; the hub token never leaves the server. */
export async function fetchFactoryJobs(signal?: AbortSignal): Promise<FactoryJobsResponse> {
	const headers = new Headers({ Accept: 'application/json' });
	if (authState.token) headers.set('Authorization', `Bearer ${authState.token}`);
	const response = await fetch('/api/factory-jobs', { headers, signal });

	if (!response.ok) {
		const details = await responseError(response);
		if (response.status === 401) authState.lockSession();
		throw new ApiError(
			response.status,
			response.statusText,
			'/api/factory-jobs',
			details.message,
			{
				error: details.code
			},
			details.code
		);
	}

	let body: unknown;
	try {
		body = await response.json();
	} catch {
		throw new ApiError(
			response.status,
			response.statusText,
			'/api/factory-jobs',
			'Invalid factory response',
			null,
			'factory_invalid_response'
		);
	}
	return parseFactoryJobs(body);
}
