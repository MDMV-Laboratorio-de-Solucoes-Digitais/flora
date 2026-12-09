<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { ApiClient } from '$lib/api/client';
	import { toChannel, type ApiChannel } from '$lib/api/mappers';
	import { authState } from '$lib/state/AuthState.svelte';
	import { permissionStore } from '$lib/state/PermissionStore.svelte';
	import type { Channel } from '$lib/types/models';
	import ChatLayout from '$lib/components/chat/ChatLayout.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { apiErrorMessage, format, t } from '$lib/i18n';

	type Workspace = { id: string; name: string };

	let workspaces = $state<Workspace[]>([]);
	let channels = $state<Channel[]>([]);
	let selectedWorkspaceId = $state(authState.workspaceId ?? '');
	let selectedChannelId = $state('');
	let newChannelName = $state('');
	let isLoading = $state(false);
	let isSaving = $state(false);
	let errorMessage = $state('');

	// 183: creation/composer affordances follow the caller's permissions
	// (backend any-of lists incl. admin fallbacks; UX only).
	const canCreateChannel = $derived(
		permissionStore.has('channel:write') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);
	const canPostMessage = $derived(
		permissionStore.has('message:write') ||
			permissionStore.has('channel:write') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);
	// 185: rename mirrors channel write; delete needs channel:delete/admins.
	const canRenameChannel = $derived(canCreateChannel);
	const canDeleteChannel = $derived(
		permissionStore.has('channel:delete') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);
	let renameDraft = $state('');
	let isRenaming = $state(false);
	let isConfirmingChannelDelete = $state(false);
	let isDeletingChannel = $state(false);
	// 189: soft-deleted channels restorable from the sidebar (same permission
	// set as creation; the server re-checks on both list and restore).
	const canRestoreChannel = $derived(canCreateChannel);
	let deletedChannels = $state<Array<Channel & { deletedAt: string | null }>>([]);
	let restoringChannelId = $state('');

	async function loadWorkspaces() {
		const result = await ApiClient.request<Workspace[]>('/api/v1/workspaces');
		workspaces = result;
		if (!selectedWorkspaceId && workspaces.length > 0) {
			selectedWorkspaceId = authState.workspaceId ?? workspaces[0].id;
		}
		if (selectedWorkspaceId) authState.setWorkspace(selectedWorkspaceId);
	}

	async function loadChannels() {
		if (!selectedWorkspaceId) {
			channels = [];
			selectedChannelId = '';
			return;
		}
		const result = await ApiClient.request<ApiChannel[]>(
			`/api/v1/channels?workspace_id=${selectedWorkspaceId}`
		);
		channels = result.map((channel) => toChannel(channel));
		if (channels.every((c) => c.id !== selectedChannelId)) {
			selectedChannelId = channels[0]?.id ?? '';
		}
	}

	async function refresh() {
		isLoading = true;
		errorMessage = '';
		try {
			await loadWorkspaces();
			await loadChannels();
		} catch (error) {
			errorMessage = apiErrorMessage(error, 'error.loadChannels');
		} finally {
			isLoading = false;
		}
	}

	async function loadDeletedChannels() {
		if (!selectedWorkspaceId || !canRestoreChannel) {
			deletedChannels = [];
			return;
		}
		const result = await ApiClient.request<ApiChannel[]>(
			`/api/v1/channels?workspace_id=${selectedWorkspaceId}&deleted=true`
		);
		deletedChannels = result.map((channel) => ({
			...toChannel(channel),
			deletedAt: channel.deleted_at ?? null
		}));
	}

	// Permissions resolve asynchronously after mount; (re)load the deleted
	// listing when the restore affordance or the workspace changes.
	let deletedLoadKey = '';
	$effect(() => {
		const key = `${selectedWorkspaceId}|${String(canRestoreChannel)}`;
		if (key === deletedLoadKey) return;
		deletedLoadKey = key;
		if (!canRestoreChannel || !selectedWorkspaceId) {
			deletedChannels = [];
			return;
		}
		void loadDeletedChannels().catch(() => {
			deletedChannels = [];
		});
	});

	function formatDeletedAt(iso: string): string {
		const date = new Date(iso);
		if (Number.isNaN(date.getTime())) return iso;
		return format('channels.deletedAt', {
			date: new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' }).format(
				date
			)
		});
	}

	async function restoreChannel(target: Channel & { deletedAt: string | null }) {
		if (restoringChannelId) return;
		restoringChannelId = target.id;
		errorMessage = '';
		try {
			const restored = await ApiClient.request<ApiChannel>(
				`/api/v1/channels/${encodeURIComponent(target.id)}/restore`,
				{ method: 'POST' }
			);
			const channel = toChannel(restored);
			deletedChannels = deletedChannels.filter((c) => c.id !== target.id);
			channels = [...channels, channel].toSorted((a, b) => a.name.localeCompare(b.name));
		} catch (error) {
			errorMessage = apiErrorMessage(error, 'error.restoreChannel');
		} finally {
			restoringChannelId = '';
		}
	}

	async function onWorkspaceChange(event: Event) {
		selectedWorkspaceId = (event.currentTarget as HTMLSelectElement).value;
		authState.setWorkspace(selectedWorkspaceId || null);
		selectedChannelId = '';
		try {
			await loadChannels();
		} catch (error) {
			errorMessage = apiErrorMessage(error, 'error.loadChannels');
		}
	}

	async function createChannel() {
		if (!selectedWorkspaceId || !newChannelName.trim()) return;
		isSaving = true;
		errorMessage = '';
		try {
			const created = await ApiClient.request<ApiChannel>('/api/v1/channels', {
				method: 'POST',
				body: JSON.stringify({
					workspace_id: selectedWorkspaceId,
					name: newChannelName.trim(),
					type: 'public'
				})
			});
			const channel = toChannel(created);
			channels = [...channels, channel].toSorted((a, b) => a.name.localeCompare(b.name));
			selectedChannelId = channel.id;
			newChannelName = '';
		} catch (error) {
			errorMessage = apiErrorMessage(error, 'error.createChannel');
		} finally {
			isSaving = false;
		}
	}

	onMount(async () => {
		if (!authState.isAuthenticated || !authState.token) {
			await goto('/login');
			return;
		}
		if (!authState.organizationId) {
			await goto('/select-org');
			return;
		}
		await refresh();
	});

	const selectedChannel = $derived(channels.find((c) => c.id === selectedChannelId) ?? null);

	// 185 r2 (H1): an armed delete-confirmation or rename draft must never
	// leak across channels — switching selection disarms both.
	$effect(() => {
		void selectedChannelId;
		renameDraft = '';
		isConfirmingChannelDelete = false;
	});

	async function renameChannel() {
		if (!selectedChannel || !canRenameChannel) return;
		const targetId = selectedChannel.id;
		const name = renameDraft.trim();
		if (!name || isRenaming || name.length > 255) return;
		isRenaming = true;
		errorMessage = '';
		try {
			const updated = await ApiClient.request<ApiChannel>(
				`/api/v1/channels/${encodeURIComponent(targetId)}`,
				{ method: 'PATCH', body: JSON.stringify({ name }) }
			);
			const channel = toChannel(updated);
			channels = channels
				.map((c) => (c.id === channel.id ? channel : c))
				.toSorted((a, b) => a.name.localeCompare(b.name));
			renameDraft = '';
		} catch (error) {
			errorMessage = apiErrorMessage(error, 'error.renameChannel');
		} finally {
			isRenaming = false;
		}
	}

	async function deleteChannel() {
		if (!selectedChannel || !canDeleteChannel || !isConfirmingChannelDelete) return;
		const targetId = selectedChannel.id;
		isDeletingChannel = true;
		errorMessage = '';
		try {
			await ApiClient.request(`/api/v1/channels/${encodeURIComponent(targetId)}`, {
				method: 'DELETE'
			});
			channels = channels.filter((c) => c.id !== targetId);
			if (selectedChannelId === targetId) {
				selectedChannelId = channels[0]?.id ?? '';
				isConfirmingChannelDelete = false;
				renameDraft = '';
			}
			// 189: the just-deleted channel must show up in the deleted section.
			void loadDeletedChannels().catch(() => {
				deletedChannels = [];
			});
		} catch (error) {
			errorMessage = apiErrorMessage(error, 'error.deleteChannel');
		} finally {
			isDeletingChannel = false;
		}
	}
</script>

<svelte:head><title>Canais · Flora</title></svelte:head>

<div class="flex h-full flex-col gap-4 p-6">
	<div class="flex flex-wrap items-end justify-between gap-4">
		<div>
			<h1 class="text-2xl font-bold tracking-tight">{t['channels.title']}</h1>
			<p class="text-sm text-muted-foreground">
				{t['channels.description']}
			</p>
		</div>
		<div class="min-w-56">
			<Label for="workspace">{t['channels.workspace']}</Label>
			<select
				id="workspace"
				class="mt-1 h-10 w-full rounded-md border bg-background px-3 text-sm"
				bind:value={selectedWorkspaceId}
				onchange={onWorkspaceChange}
				disabled={isLoading || workspaces.length === 0}
			>
				{#if workspaces.length === 0}
					<option value="">{t['channels.noWorkspaces']}</option>
				{:else}
					{#each workspaces as workspace (workspace.id)}
						<option value={workspace.id}>{workspace.name}</option>
					{/each}
				{/if}
			</select>
		</div>
	</div>

	{#if errorMessage}
		<div
			class="rounded-md border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive"
		>
			{errorMessage}
		</div>
	{/if}

	<div class="grid min-h-0 flex-1 gap-4 lg:grid-cols-[280px_minmax(0,1fr)]">
		<section class="flex min-h-0 flex-col rounded-md border bg-card">
			<div class="border-b p-3">
				{#if canCreateChannel}
					<Label for="new-channel">{t['channels.newChannel']}</Label>
					<div class="mt-2 flex gap-2">
						<Input
							id="new-channel"
							bind:value={newChannelName}
							placeholder={t['channels.namePlaceholder']}
							disabled={!selectedWorkspaceId || isSaving}
							onkeydown={(event_) => event_.key === 'Enter' && createChannel()}
						/>
						<Button
							onclick={createChannel}
							disabled={!selectedWorkspaceId || !newChannelName.trim() || isSaving}
						>
							{t['channels.create']}
						</Button>
					</div>
				{/if}
			</div>
			<div class="flex-1 overflow-y-auto p-2">
				{#if isLoading}
					<p class="p-2 text-sm text-muted-foreground">{t['channels.loading']}</p>
				{:else if channels.length === 0}
					<p class="p-2 text-sm text-muted-foreground">{t['channels.empty']}</p>
				{:else}
					<div class="space-y-1">
						{#each channels as channel (channel.id)}
							<button
								type="button"
								class="w-full rounded-md px-3 py-2 text-left text-sm transition-colors {selectedChannelId ===
								channel.id
									? 'bg-primary/10 text-foreground'
									: 'hover:bg-muted'}"
								onclick={() => (selectedChannelId = channel.id)}
							>
								# {channel.name}
							</button>
						{/each}
					</div>
				{/if}
			</div>
			{#if canRestoreChannel}
				<div class="border-t p-3">
					<h3 class="text-sm font-semibold">{t['channels.deletedTitle']}</h3>
					{#if deletedChannels.length === 0}
						<p class="mt-1 text-sm text-muted-foreground">{t['channels.deletedEmpty']}</p>
					{:else}
						<ul class="mt-2 space-y-2">
							{#each deletedChannels as channel (channel.id)}
								<li class="rounded-md border p-2">
									<p class="text-sm font-medium"># {channel.name}</p>
									{#if channel.deletedAt}
										<p class="text-xs text-muted-foreground">
											{formatDeletedAt(channel.deletedAt)}
										</p>
									{/if}
									<Button
										size="xs"
										variant="outline"
										class="mt-1"
										disabled={restoringChannelId === channel.id}
										onclick={() => void restoreChannel(channel)}
										aria-label={format('channels.restoreAria', { name: channel.name })}
									>
										{t['channels.restore']}
									</Button>
								</li>
							{/each}
						</ul>
					{/if}
				</div>
			{/if}
		</section>

		<section class="min-h-0 rounded-md border bg-background">
			<div class="flex h-full flex-col">
				<div class="border-b px-4 py-3">
					<div class="flex flex-wrap items-center justify-between gap-2">
						<h2 class="font-semibold">
							{selectedChannel ? `# ${selectedChannel.name}` : t['channels.noneSelected']}
						</h2>
						{#if selectedChannel && canRenameChannel}
							<div class="flex items-center gap-2">
								<Input
									id="rename-channel"
									class="h-8 w-44"
									bind:value={renameDraft}
									placeholder={selectedChannel.name}
									aria-label={t['channels.rename']}
									disabled={isRenaming}
									onkeydown={(event_) => event_.key === 'Enter' && void renameChannel()}
								/>
								<Button
									size="sm"
									variant="outline"
									onclick={() => void renameChannel()}
									disabled={isRenaming || !renameDraft.trim()}
								>
									{t['channels.rename']}
								</Button>
							</div>
						{/if}
					</div>
					{#if selectedChannel && canDeleteChannel}
						{#if isConfirmingChannelDelete}
							<div class="mt-2 flex items-center gap-2">
								<Button
									size="sm"
									variant="destructive"
									onclick={() => void deleteChannel()}
									disabled={isDeletingChannel}
								>
									{t['channels.deleteConfirm']}
								</Button>
								<Button
									size="sm"
									variant="outline"
									onclick={() => (isConfirmingChannelDelete = false)}
									disabled={isDeletingChannel}
								>
									{t['channels.cancel']}
								</Button>
							</div>
						{:else}
							<Button
								size="xs"
								variant="ghost"
								class="mt-1 text-destructive hover:bg-destructive/10 hover:text-destructive"
								onclick={() => (isConfirmingChannelDelete = true)}
							>
								{t['channels.delete']}
							</Button>
						{/if}
					{/if}
				</div>
				<div class="min-h-0 flex-1">
					<ChatLayout channelId={selectedChannelId} canSend={canPostMessage} />
				</div>
			</div>
		</section>
	</div>
</div>
