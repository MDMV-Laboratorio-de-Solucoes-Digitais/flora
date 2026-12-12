import { ApiClient } from '$lib/api/client';

export type AuthMethod = 'password' | 'oidc';

type StoredAuth = {
	token: string | null;
	user: Record<string, unknown> | null;
	organizationId: string | null;
	workspaceId: string | null;
	hasPendingPasswordChange: boolean;
	authMethod: AuthMethod | null;
};

const STORAGE_KEY = 'flora.auth.v1';

function canUseStorage(): boolean {
	return globalThis.window !== undefined;
}

function loadStoredAuth(): StoredAuth {
	if (!canUseStorage()) {
		return {
			token: null,
			user: null,
			organizationId: null,
			workspaceId: null,
			hasPendingPasswordChange: false,
			authMethod: null
		};
	}
	try {
		const raw = localStorage.getItem(STORAGE_KEY);
		if (!raw)
			return {
				token: null,
				user: null,
				organizationId: null,
				workspaceId: null,
				hasPendingPasswordChange: false,
				authMethod: null
			};
		const parsed = JSON.parse(raw) as Partial<StoredAuth>;
		return {
			token: typeof parsed.token === 'string' ? parsed.token : null,
			user: parsed.user && typeof parsed.user === 'object' ? parsed.user : null,
			organizationId: typeof parsed.organizationId === 'string' ? parsed.organizationId : null,
			workspaceId: typeof parsed.workspaceId === 'string' ? parsed.workspaceId : null,
			hasPendingPasswordChange: parsed.hasPendingPasswordChange === true,
			authMethod:
				parsed.authMethod === 'password' || parsed.authMethod === 'oidc' ? parsed.authMethod : null
		};
	} catch {
		return {
			token: null,
			user: null,
			organizationId: null,
			workspaceId: null,
			hasPendingPasswordChange: false,
			authMethod: null
		};
	}
}

export class AuthState {
	token = $state<string | null>(null);
	user = $state<Record<string, unknown> | null>(null);
	organizationId = $state<string | null>(null);
	workspaceId = $state<string | null>(null);
	hasPendingPasswordChange = $state(false);
	authMethod = $state<AuthMethod | null>(null);
	isAuthenticated = $state(false);
	isSessionLocked = $state(false);
	isInvalidated = $state(false);
	gracePeriodTimeout: ReturnType<typeof setTimeout> | null = null;

	constructor() {
		const stored = loadStoredAuth();
		this.token = stored.token;
		this.user = stored.user;
		this.organizationId = stored.organizationId;
		this.workspaceId = stored.workspaceId;
		this.hasPendingPasswordChange = stored.hasPendingPasswordChange;
		this.authMethod = stored.authMethod;
		this.isAuthenticated = Boolean(stored.token);
	}

	private persist() {
		if (!canUseStorage()) return;
		const payload: StoredAuth = {
			token: this.token,
			user: this.user,
			organizationId: this.organizationId,
			workspaceId: this.workspaceId,
			hasPendingPasswordChange: this.hasPendingPasswordChange,
			authMethod: this.authMethod
		};
		try {
			localStorage.setItem(STORAGE_KEY, JSON.stringify(payload));
		} catch {
			// ignore storage failures in minimal slice
		}
	}

	login(
		token: string,
		user: Record<string, unknown>,
		organizationId: string | null = null,
		hasPendingPasswordChange = false,
		authMethod: AuthMethod | null = null
	) {
		this.token = token;
		this.user = user;
		this.organizationId = organizationId;
		this.workspaceId = null;
		this.hasPendingPasswordChange = hasPendingPasswordChange;
		this.authMethod = authMethod;
		this.isAuthenticated = true;
		this.isSessionLocked = false;
		this.isInvalidated = false;
		if (this.gracePeriodTimeout) {
			clearTimeout(this.gracePeriodTimeout);
			this.gracePeriodTimeout = null;
		}
		this.persist();
	}

	setSession(
		token: string,
		user: Record<string, unknown>,
		organizationId: string | null = null,
		hasPendingPasswordChange = false,
		authMethod: AuthMethod | null = null
	) {
		this.login(token, user, organizationId, hasPendingPasswordChange, authMethod);
	}

	setOrganization(token: string, organizationId: string) {
		this.token = token;
		this.organizationId = organizationId;
		this.workspaceId = null;
		this.isAuthenticated = true;
		this.isSessionLocked = false;
		this.isInvalidated = false;
		if (this.gracePeriodTimeout) {
			clearTimeout(this.gracePeriodTimeout);
			this.gracePeriodTimeout = null;
		}
		this.persist();
	}

	setWorkspace(workspaceId: string | null) {
		this.workspaceId = workspaceId;
		this.persist();
	}

	clearPendingPasswordChange() {
		this.hasPendingPasswordChange = false;
		this.persist();
	}

	logout() {
		// C046/C2: invalidate the session server-side, not just in localStorage —
		// a stolen JWT would otherwise stay valid until `exp`. The backend revokes
		// the session's jti, so the token fails verify_bearer_token immediately.
		// Capture the token first, but clear local state SYNCHRONOUSLY (keeps this
		// method compatible with its fire-and-forget callers and never leaves a
		// token in memory while the network responds), then POST best-effort.
		// OWASP Session Management CS / ASVS V14.3.1: cleanup must not depend on
		// network success.
		const token = this.token;
		const revoke = (async () => {
			if (!token) return;
			try {
				// F1 (author-blind 046): pass the captured token explicitly instead of
				// relying on the global authState.token at request time. A future await
				// or a non-singleton instance would otherwise send an unauthenticated
				// POST -> backend 204 -> session never revoked.
				const response = await ApiClient.request<{ end_session_url?: string }>(
					'/api/v1/auth/logout',
					{
						method: 'POST',
						headers: { Authorization: `Bearer ${token}` }
					}
				);
				// G2: RP-initiated logout when the API returns an end-session URL.
				const endSessionUrl = response.end_session_url;
				if (endSessionUrl && typeof location !== 'undefined') {
					location.assign(endSessionUrl);
				}
			} catch {
				// Ignore: local logout must still complete.
			}
		})();
		void revoke; // fire-and-forget: local cleanup is synchronous and authoritative.
		this.token = null;
		this.user = null;
		this.organizationId = null;
		this.workspaceId = null;
		this.hasPendingPasswordChange = false;
		this.authMethod = null;
		this.isAuthenticated = false;
		this.isSessionLocked = false;
		if (this.gracePeriodTimeout) {
			clearTimeout(this.gracePeriodTimeout);
			this.gracePeriodTimeout = null;
		}
		if (canUseStorage()) {
			try {
				localStorage.removeItem(STORAGE_KEY);
			} catch {
				// ignore
			}
		}
	}

	lockSession() {
		if (this.isSessionLocked) return;
		this.isSessionLocked = true;

		// 5 minute grace period before full logout
		this.gracePeriodTimeout = setTimeout(
			() => {
				this.logout();
			},
			5 * 60 * 1000
		);
	}

	invalidate() {
		this.isInvalidated = true;
		this.logout();
	}
}

export const authState = new AuthState();
