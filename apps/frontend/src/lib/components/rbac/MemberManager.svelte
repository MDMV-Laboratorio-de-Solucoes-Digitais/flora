<script lang="ts">
	import { tick } from 'svelte';
	import {
		addOrganizationMember,
		assignRoleToMember,
		fetchOrganizationMembers,
		fetchRoles,
		revokeRoleFromMember
	} from '$lib/api/roles';
	import { authState } from '$lib/state/AuthState.svelte';
	import { memberStore } from '$lib/state/MemberStore.svelte';
	import { roleStore } from '$lib/state/RoleStore.svelte';
	import type { OrganizationMemberItem } from '$lib/types/models';
	import {
		canManageMember,
		isAccountExistsConflict,
		validateAddMemberForm
	} from '$lib/utils/members';
	import { buildNotificationContextKey } from '$lib/utils/notifications';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import PasswordGeneratorField from '$lib/components/auth/PasswordGeneratorField.svelte';
	import { apiErrorMessage, format, t, type TranslationKey } from '$lib/i18n';

	let memberEmail = $state('');
	let memberRoleId = $state('');
	let shouldCreateLocalAccount = $state(false);
	let memberDisplayName = $state('');
	let memberPassword = $state('');
	let draftRoleIds = $state<Record<string, string>>({});
	let isMutating = $state(false);
	let errorMessage = $state('');
	let submitErrorMessage = $state('');
	let shouldOfferExistingReuse = $state(false);
	let submitErrorElement = $state<HTMLDivElement | null>(null);
	let successMessage = $state('');
	let observedContextKey: string | null = null;

	const currentUserId = $derived(typeof authState.user?.id === 'string' ? authState.user.id : null);
	const defaultAddRoleId = $derived(
		roleStore.roles.find((role) => role.name === 'Member')?.id ?? roleStore.roles[0]?.id ?? ''
	);
	const effectiveAddRoleId = $derived(
		roleStore.roles.some((role) => role.id === memberRoleId) ? memberRoleId : defaultAddRoleId
	);

	function contextKey(): string | null {
		return buildNotificationContextKey(authState);
	}

	function describeError(
		error: unknown,
		fallback: TranslationKey,
		conflictKey?: TranslationKey
	): string {
		const apiError = error as { status?: unknown; code?: unknown } | null;
		if (apiError?.status === 403) return t['members.forbidden'];
		if (apiError?.status === 404) return t['members.notFound'];
		if (conflictKey && (apiError?.status === 409 || apiError?.code === 'conflict')) {
			return t[conflictKey];
		}
		return apiErrorMessage(error, fallback);
	}

	function draftRoleFor(member: OrganizationMemberItem): string {
		const candidate = draftRoleIds[member.userId];
		return candidate && roleStore.roles.some((role) => role.id === candidate)
			? candidate
			: member.roleId;
	}

	async function loadMembers(shouldForce = false) {
		const key = contextKey();
		if (!key) return;
		memberStore.syncContext(key);
		roleStore.syncContext(key);
		errorMessage = '';
		try {
			await Promise.all([
				memberStore.load({ contextKey: key, shouldForce, fetcher: fetchOrganizationMembers }),
				roleStore.roles.length === 0
					? roleStore.load({ contextKey: key, fetcher: fetchRoles })
					: Promise.resolve(true)
			]);
		} catch (error) {
			if (contextKey() === key) errorMessage = describeError(error, 'error.loadMembers');
		}
	}

	async function assignMemberRole(member: OrganizationMemberItem) {
		if (isMutating || memberStore.isLoading || !canManageMember(member, currentUserId)) return;
		const targetRoleId = draftRoleFor(member);
		if (!targetRoleId || targetRoleId === member.roleId) return;
		const key = contextKey();
		if (!key) return;

		isMutating = true;
		errorMessage = '';
		successMessage = '';
		try {
			await assignRoleToMember(targetRoleId, member.userId);
			if (contextKey() === key) {
				const roleName =
					roleStore.roles.find((role) => role.id === targetRoleId)?.name ?? member.roleName;
				memberStore.updateRoleLocal(member.userId, targetRoleId, roleName);
				draftRoleIds = { ...draftRoleIds, [member.userId]: targetRoleId };
				successMessage = format('members.roleUpdated', {
					name: member.displayName,
					role: roleName
				});
			}
		} catch (error) {
			if (contextKey() === key) errorMessage = describeError(error, 'error.assignRole');
		} finally {
			isMutating = false;
		}
	}

	async function removeMember(member: OrganizationMemberItem) {
		if (isMutating || memberStore.isLoading || !canManageMember(member, currentUserId)) return;
		const key = contextKey();
		if (!key) return;

		isMutating = true;
		errorMessage = '';
		successMessage = '';
		try {
			await revokeRoleFromMember(member.roleId, member.userId);
			if (contextKey() === key) {
				memberStore.remove(member.userId);
				successMessage = format('members.removed', { name: member.displayName });
			}
		} catch (error) {
			if (contextKey() === key) {
				errorMessage = describeError(error, 'error.revokeRole', 'members.roleConflict');
			}
		} finally {
			isMutating = false;
		}
	}

	function clearSubmitError() {
		submitErrorMessage = '';
		shouldOfferExistingReuse = false;
	}

	async function focusSubmitError() {
		await tick();
		submitErrorElement?.focus();
	}

	async function performAddMember() {
		if (isMutating || memberStore.isLoading) return;
		const roleId = effectiveAddRoleId;
		const invalid = validateAddMemberForm({
			email: memberEmail,
			roleId,
			createNewAccount: shouldCreateLocalAccount,
			displayName: memberDisplayName,
			password: memberPassword
		});
		successMessage = '';
		if (invalid) {
			clearSubmitError();
			submitErrorMessage = t[invalid];
			void focusSubmitError();
			return;
		}
		const key = contextKey();
		if (!key) return;

		const shouldProvisionNewAccount = shouldCreateLocalAccount;
		isMutating = true;
		clearSubmitError();
		try {
			const created = await addOrganizationMember({
				email: memberEmail,
				roleId,
				displayName: shouldProvisionNewAccount ? memberDisplayName : undefined,
				password: shouldProvisionNewAccount ? memberPassword : undefined
			});
			if (contextKey() === key) {
				memberStore.upsert(created);
				draftRoleIds = { ...draftRoleIds, [created.userId]: created.roleId };
				memberEmail = '';
				memberDisplayName = '';
				memberPassword = '';
				shouldCreateLocalAccount = false;
				successMessage = format('members.added', { name: created.displayName });
			}
		} catch (error) {
			if (contextKey() === key) {
				submitErrorMessage = describeError(
					error,
					'error.addMember',
					shouldProvisionNewAccount ? 'members.accountExistsConflict' : 'members.duplicate'
				);
				shouldOfferExistingReuse = isAccountExistsConflict(error, shouldProvisionNewAccount);
				void focusSubmitError();
			}
		} finally {
			isMutating = false;
		}
	}

	async function submitAddMember(event: SubmitEvent) {
		event.preventDefault();
		await performAddMember();
	}

	// Cycle 188: re-add the already-registered account in one action. The backend
	// reuses the existing user without a password; its credential stays unchanged.
	async function reuseExistingAccount() {
		// Guard before touching the typed input: never destroy it for a no-op (188 ACR).
		if (isMutating || memberStore.isLoading) return;
		shouldCreateLocalAccount = false;
		memberDisplayName = '';
		memberPassword = '';
		clearSubmitError();
		await performAddMember();
	}

	$effect(() => {
		const key = contextKey();
		if (!key) {
			observedContextKey = null;
			memberStore.clear();
			draftRoleIds = {};
			memberEmail = '';
			memberRoleId = '';
			memberDisplayName = '';
			memberPassword = '';
			shouldCreateLocalAccount = false;
			errorMessage = '';
			clearSubmitError();
			successMessage = '';
			return;
		}
		if (key === observedContextKey) {
			return;
		}

		observedContextKey = key;
		draftRoleIds = {};
		memberEmail = '';
		memberRoleId = '';
		memberDisplayName = '';
		memberPassword = '';
		shouldCreateLocalAccount = false;
		errorMessage = '';
		clearSubmitError();
		successMessage = '';
		void loadMembers();
	});
</script>

<section class="space-y-4 rounded-lg border p-6 shadow-sm" aria-labelledby="members-title">
	<div class="flex flex-wrap items-start justify-between gap-4">
		<div class="space-y-2">
			<h2 id="members-title" class="text-2xl font-bold tracking-tight">{t['members.title']}</h2>
			<p class="text-sm text-muted-foreground">{t['members.description']}</p>
		</div>
		<Button
			variant="outline"
			size="sm"
			disabled={memberStore.isLoading || isMutating}
			onclick={() => loadMembers(true)}
		>
			{t['members.refresh']}
		</Button>
	</div>

	{#if errorMessage}
		<div role="alert" class="text-sm text-destructive">{errorMessage}</div>
	{/if}
	{#if successMessage}
		<div role="status" class="text-sm text-green-700 dark:text-green-400">{successMessage}</div>
	{/if}

	{#if memberStore.isLoading}
		<p class="text-sm text-muted-foreground">{t['members.loading']}</p>
	{:else if memberStore.members.length === 0}
		<p class="text-sm text-muted-foreground">{t['members.empty']}</p>
	{:else}
		<ul class="space-y-2">
			{#each memberStore.members as member (member.userId)}
				<li class="flex flex-wrap items-center justify-between gap-4 rounded-md border p-3">
					<div class="space-y-1">
						<div class="flex flex-wrap items-center gap-2">
							<span class="font-medium">{member.displayName}</span>
							<Badge variant="outline">{member.roleName}</Badge>
							{#if currentUserId && member.userId === currentUserId}
								<Badge variant="secondary">{t['members.you']}</Badge>
							{/if}
						</div>
						<p class="text-sm text-muted-foreground">{member.email}</p>
					</div>

					{#if canManageMember(member, currentUserId)}
						{@const draftRoleId = draftRoleFor(member)}
						<div class="flex flex-wrap items-center gap-2">
							<label for={`member-role-${member.userId}`} class="sr-only">
								{format('members.roleLabel', { name: member.displayName })}
							</label>
							<select
								id={`member-role-${member.userId}`}
								class="h-8 rounded-lg border border-input bg-background px-2.5 text-sm text-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
								value={draftRoleId}
								disabled={isMutating || memberStore.isLoading || roleStore.roles.length === 0}
								onchange={(event) => {
									draftRoleIds = { ...draftRoleIds, [member.userId]: event.currentTarget.value };
								}}
							>
								{#each roleStore.roles as role (role.id)}
									<option value={role.id}>{role.name}</option>
								{/each}
							</select>
							<Button
								type="button"
								variant="outline"
								size="sm"
								aria-label={format('members.saveRoleAria', { name: member.displayName })}
								disabled={isMutating || memberStore.isLoading || draftRoleId === member.roleId}
								onclick={() => assignMemberRole(member)}
							>
								{t['members.saveRole']}
							</Button>
							<Button
								type="button"
								variant="outline"
								size="sm"
								aria-label={format('members.removeAria', { name: member.displayName })}
								disabled={isMutating || memberStore.isLoading}
								onclick={() => removeMember(member)}
							>
								{t['members.remove']}
							</Button>
						</div>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}

	<form class="space-y-4 border-t pt-4" novalidate onsubmit={submitAddMember}>
		<h3 class="text-lg font-semibold">{t['members.addTitle']}</h3>
		<div class="grid gap-4 md:grid-cols-2">
			<div class="space-y-2">
				<Label for="member-email">{t['members.emailLabel']}</Label>
				<Input
					id="member-email"
					type="email"
					bind:value={memberEmail}
					placeholder={t['members.emailPlaceholder']}
					aria-describedby={submitErrorMessage ? 'member-submit-error' : undefined}
					oninput={() => clearSubmitError()}
				/>
			</div>
			<div class="space-y-2">
				<Label for="member-add-role">{t['members.roleSelectLabel']}</Label>
				<select
					id="member-add-role"
					class="flex h-9 w-full rounded-md border border-input bg-background px-3 py-1 text-sm text-foreground shadow-xs focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
					value={effectiveAddRoleId}
					disabled={isMutating || roleStore.roles.length === 0}
					onchange={(event) => {
						memberRoleId = event.currentTarget.value;
					}}
				>
					{#each roleStore.roles as role (role.id)}
						<option value={role.id}>{role.name}</option>
					{/each}
				</select>
			</div>
		</div>

		<div class="flex items-center gap-2">
			<input
				id="member-create-account"
				type="checkbox"
				class="size-4 rounded border-input accent-primary"
				bind:checked={shouldCreateLocalAccount}
				disabled={isMutating}
				onchange={() => clearSubmitError()}
			/>
			<Label for="member-create-account" class="cursor-pointer text-sm font-normal">
				{t['members.createLocalAccount']}
			</Label>
		</div>

		{#if shouldCreateLocalAccount}
			<div class="grid gap-4 rounded-md border bg-muted/20 p-4">
				<div class="space-y-2">
					<Label for="member-display-name">{t['members.displayNameLabel']}</Label>
					<Input
						id="member-display-name"
						type="text"
						bind:value={memberDisplayName}
						placeholder={t['members.displayNamePlaceholder']}
						autocomplete="off"
						data-1p-ignore="true"
						data-bwignore="true"
						data-lpignore="true"
						disabled={isMutating}
					/>
				</div>
				<PasswordGeneratorField
					id="member-password"
					label={t['members.passwordLabel']}
					bind:value={memberPassword}
					minlength={15}
					placeholder={t['auth.setup.adminPasswordPlaceholder']}
					disabled={isMutating}
					mode="admin-provision"
				/>
			</div>
		{/if}

		{#if submitErrorMessage}
			<div
				id="member-submit-error"
				bind:this={submitErrorElement}
				role="alert"
				tabindex="-1"
				class="rounded-md border border-destructive/30 bg-destructive/5 p-3 text-sm text-destructive outline-none"
			>
				<p>{submitErrorMessage}</p>
				{#if shouldOfferExistingReuse}
					<p class="mt-1">{t['members.existingAccountHint']}</p>
					<Button
						type="button"
						variant="outline"
						class="mt-2"
						disabled={isMutating}
						onclick={() => void reuseExistingAccount()}
					>
						{t['members.addExistingSubmit']}
					</Button>
				{/if}
			</div>
		{/if}

		<Button type="submit" disabled={isMutating || memberStore.isLoading || !effectiveAddRoleId}>
			{t['members.addSubmit']}
		</Button>
	</form>
</section>
