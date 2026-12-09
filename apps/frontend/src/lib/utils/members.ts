import type { TranslationKey } from '$lib/i18n';
import type { OrganizationMemberItem } from '$lib/types/models';
import { isValidFloraPassword } from '$lib/utils/passwordGenerator';

export interface ApiOrganizationMember {
	user_id: string;
	email: string;
	display_name: string;
	role_id: string;
	role_name: string;
	joined_at: string;
}

export function toOrganizationMemberItem(api: ApiOrganizationMember): OrganizationMemberItem {
	return {
		userId: api.user_id,
		email: api.email,
		displayName: api.display_name,
		roleId: api.role_id,
		roleName: api.role_name,
		joinedAt: api.joined_at
	};
}

/**
 * True when an add-member attempt was rejected because the e-mail already has
 * an account while a new local account (with password) was requested (188).
 * The backend leaves the existing user untouched in this case (anti-takeover,
 * cycle 135); the existing-account reuse path is offered instead.
 */
export function isAccountExistsConflict(
	error: unknown,
	shouldCreateLocalAccount: boolean
): boolean {
	if (!shouldCreateLocalAccount) return false;
	if (typeof error !== 'object' || error === null) return false;
	const apiError = error as { status?: unknown };
	// The backend signals account-exists as DuplicateEntry → HTTP 409 (cycle 135);
	// a bare error code alone is not enough to offer the reuse path.
	return apiError.status === 409;
}

export function canManageMember(
	member: Pick<OrganizationMemberItem, 'userId'>,
	actorUserId: string | null | undefined
): boolean {
	return Boolean(actorUserId && member.userId !== actorUserId);
}

export function validateAddMemberForm(form: {
	email: string;
	roleId: string;
	createNewAccount?: boolean;
	displayName?: string;
	password?: string;
}): TranslationKey | null {
	const email = form.email.trim();
	if (email.length === 0 || !email.includes('@')) {
		return 'members.emailInvalid';
	}
	if (form.roleId.trim().length === 0) {
		return 'members.roleRequired';
	}
	if (form.createNewAccount) {
		if ((form.displayName ?? '').trim().length === 0) {
			return 'members.displayNameRequired';
		}
		if (!isValidFloraPassword(form.password ?? '')) {
			return 'members.passwordInvalid';
		}
	}
	return null;
}
