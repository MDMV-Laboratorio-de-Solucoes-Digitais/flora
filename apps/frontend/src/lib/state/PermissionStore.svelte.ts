import { hasPermission as hasPermissionIn, type Permission } from '$lib/utils/permissions';
import type { MyPermissions } from '$lib/types/models';

export interface LoadPermissionsOptions {
	/** `${userId}|${organizationId}` — identity-scoped, token-independent. */
	contextKey: string;
	userId: string;
	organizationId: string;
	fetcher: () => Promise<MyPermissions>;
}

interface CachedPermissions {
	userId: string;
	organizationId: string;
	permissions: string[];
	roleName: string | null;
}

/**
 * Session-scoped mirror of the caller's own role permissions (183).
 * UX only: the server enforces every mutation; this store hides
 * affordances the server would deny. Fail-closed on load error
 * (empty set); cleared on logout. A successful load is cached by
 * (userId, organizationId) so token rotation/re-login within the same
 * session does not refetch — one less request against the shared
 * 100 req/min general rate bucket.
 */
export class PermissionStore {
	private activeContextKey: string | null = null;
	private loadSequence = 0;
	private pendingContextKey: string | null = null;
	private pendingLoad: Promise<boolean> | null = null;
	private cache: CachedPermissions | null = null;

	permissions = $state<string[]>([]);
	roleName = $state<string | null>(null);
	isLoading = $state(false);

	private invalidateState(shouldClearItems: boolean) {
		this.loadSequence += 1;
		this.pendingContextKey = null;
		this.pendingLoad = null;
		this.isLoading = false;
		if (!shouldClearItems) {
			return;
		}

		this.permissions = [];
		this.roleName = null;
	}

	syncContext(nextContextKey: string | null): boolean {
		if (nextContextKey === this.activeContextKey) {
			return false;
		}
		this.activeContextKey = nextContextKey;
		this.invalidateState(true);
		return true;
	}

	clear() {
		this.activeContextKey = null;
		this.cache = null;
		this.invalidateState(true);
	}

	has(permission: Permission): boolean {
		return hasPermissionIn(this.permissions, permission);
	}

	async load(options: LoadPermissionsOptions): Promise<boolean> {
		const { contextKey, userId, organizationId, fetcher } = options;
		if (!contextKey || contextKey !== this.activeContextKey) return false;
		if (this.pendingLoad && this.pendingContextKey === contextKey) {
			return this.pendingLoad;
		}
		// Cache hit for the same identity: apply without touching the network
		// (token rotation must not spend rate-limit budget).
		if (
			this.cache &&
			this.cache.userId === userId &&
			this.cache.organizationId === organizationId
		) {
			this.permissions = [...this.cache.permissions];
			this.roleName = this.cache.roleName;
			return true;
		}
		const sequence = ++this.loadSequence;
		this.isLoading = true;
		this.pendingContextKey = contextKey;
		const request = (async () => {
			try {
				const mine = await fetcher();
				if (sequence !== this.loadSequence || contextKey !== this.activeContextKey) {
					return false;
				}
				this.permissions = [...mine.permissions];
				this.roleName = mine.roleName;
				this.cache = {
					userId,
					organizationId,
					permissions: [...mine.permissions],
					roleName: mine.roleName
				};
				return true;
			} catch {
				// Fail closed: hide write affordances rather than flash them.
				if (sequence === this.loadSequence && contextKey === this.activeContextKey) {
					this.permissions = [];
					this.roleName = null;
				}
				return false;
			} finally {
				if (sequence === this.loadSequence) {
					this.isLoading = false;
					this.pendingContextKey = null;
					this.pendingLoad = null;
				}
			}
		})();
		this.pendingLoad = request;
		return request;
	}
}

export const permissionStore = new PermissionStore();
