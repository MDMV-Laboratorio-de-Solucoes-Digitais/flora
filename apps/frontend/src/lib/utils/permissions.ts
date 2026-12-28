/** Canonical permission strings (mirrors the `Permission` enum in flora-core). */
export type Permission =
	| 'org:read'
	| 'org:write'
	| 'org:admin'
	| 'workspace:read'
	| 'workspace:write'
	| 'workspace:admin'
	| 'channel:read'
	| 'channel:write'
	| 'channel:delete'
	| 'message:read'
	| 'message:write'
	| 'message:edit'
	| 'message:delete'
	| 'task:read'
	| 'task:write'
	| 'task:assign'
	| 'task:delete'
	| 'file:read'
	| 'file:write'
	| 'file:delete'
	| 'search:global'
	| 'notification:read'
	| 'role:read'
	| 'role:write'
	| 'member:read'
	| 'member:invite'
	| 'member:remove'
	| 'factory:read';

/**
 * Legacy PascalCase aliases from the seed dataset. The API canonicalizes
 * server-side, but the client tolerates them defensively (defense in depth).
 */
const LEGACY_ALIASES = new Map<string, Permission>([
	['OrganizationRead', 'org:read'],
	['OrganizationWrite', 'org:write'],
	['OrganizationAdmin', 'org:admin'],
	['WorkspaceRead', 'workspace:read'],
	['WorkspaceWrite', 'workspace:write'],
	['WorkspaceAdmin', 'workspace:admin'],
	['ChannelRead', 'channel:read'],
	['ChannelWrite', 'channel:write'],
	['ChannelDelete', 'channel:delete'],
	['MessageRead', 'message:read'],
	['MessageWrite', 'message:write'],
	['MessageEdit', 'message:edit'],
	['MessageDelete', 'message:delete'],
	['TaskRead', 'task:read'],
	['TaskWrite', 'task:write'],
	['TaskAssign', 'task:assign'],
	['TaskDelete', 'task:delete'],
	['FileRead', 'file:read'],
	['FileWrite', 'file:write'],
	['FileDelete', 'file:delete'],
	['SearchRead', 'search:global'],
	['SearchGlobal', 'search:global'],
	['NotificationRead', 'notification:read'],
	['RoleRead', 'role:read'],
	['RoleWrite', 'role:write'],
	['MemberRead', 'member:read'],
	['MemberInvite', 'member:invite'],
	['MemberRemove', 'member:remove'],
	['FactoryRead', 'factory:read']
]);

export interface ApiMyPermissions {
	role_id: string;
	role_name: string;
	permissions: unknown;
}

/**
 * Normalizes a raw permission list: maps legacy aliases to canonical,
 * drops non-strings and unknown strings, keeps `*` as-is.
 */
export function normalizePermissions(raw: unknown): string[] {
	if (!Array.isArray(raw)) return [];
	const normalized: string[] = [];
	for (const value of raw) {
		if (typeof value !== 'string') continue;
		const canonical = LEGACY_ALIASES.get(value) ?? value;
		if (normalized.includes(canonical)) continue;
		normalized.push(canonical);
	}
	return normalized;
}

export function toMyPermissions(api: ApiMyPermissions): {
	roleId: string;
	roleName: string;
	permissions: string[];
	isWildcard: boolean;
} {
	const permissions = normalizePermissions(api.permissions);
	return {
		roleId: api.role_id,
		roleName: api.role_name,
		permissions,
		isWildcard: permissions.includes('*')
	};
}

/**
 * Mirrors the backend's any-of permission semantics (`ensure_any_permission_in_tx`):
 * wildcard `*` grants everything; otherwise the canonical (or legacy) name
 * must be present. This is UX gating only — the server stays authoritative.
 */
export function hasPermission(granted: readonly string[], required: Permission): boolean {
	if (granted.includes('*')) return true;
	const normalized = normalizePermissions(granted);
	return normalized.includes(required);
}
