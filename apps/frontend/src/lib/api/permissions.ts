import { ApiClient } from './client';
import { toMyPermissions, type ApiMyPermissions } from '$lib/utils/permissions';
import type { MyPermissions } from '$lib/types/models';

export async function fetchMyPermissions(): Promise<MyPermissions> {
	const response = await ApiClient.request<ApiMyPermissions>('/api/v1/roles/me');
	return toMyPermissions(response);
}
