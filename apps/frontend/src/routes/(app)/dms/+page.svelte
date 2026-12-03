<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { goto } from '$app/navigation';
	import {
		listDms,
		openDm,
		listDmMessages,
		sendDmMessage,
		type DmConversation,
		type DmMessage
	} from '$lib/api/dms';
	import { fetchOrganizationMembers } from '$lib/api/roles';
	import { authState } from '$lib/state/AuthState.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Label } from '$lib/components/ui/label';
	import { apiErrorMessage, t } from '$lib/i18n';
	import { authorInitials, formatAuthorName } from '$lib/utils/chatAuthor';
	import type { OrganizationMemberItem } from '$lib/types/models';

	let conversations = $state<DmConversation[]>([]);
	let members = $state<OrganizationMemberItem[]>([]);
	let messages = $state<DmMessage[]>([]);
	let selectedConversationId = $state('');
	let selectedMemberId = $state('');
	let draft = $state('');
	let isLoading = $state(true);
	let isLoadingMessages = $state(false);
	let isOpening = $state(false);
	let isSending = $state(false);
	let loadError = $state('');
	let messageError = $state('');
	let sendError = $state('');
	let messagesPanel = $state<HTMLElement | null>(null);
	let messageRequest = 0;

	const selectedConversation = $derived(
		conversations.find((conversation) => conversation.id === selectedConversationId) ?? null
	);

	function currentUserId(): string | null {
		const id = authState.user?.id;
		return typeof id === 'string' ? id : null;
	}

	function formatTimestamp(value: string | null): string {
		if (!value) return '';
		const date = new Date(value);
		if (Number.isNaN(date.getTime())) return '';
		return date.toLocaleString('pt-BR', {
			day: '2-digit',
			month: '2-digit',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	async function scrollToLatest() {
		await tick();
		if (messagesPanel) messagesPanel.scrollTop = messagesPanel.scrollHeight;
	}

	async function loadMembers() {
		try {
			const result = await fetchOrganizationMembers();
			const selfId = currentUserId();
			members = result.filter((member) => member.userId !== selfId);
		} catch {
			members = [];
		}
		if (members.every((member) => member.userId !== selectedMemberId)) {
			selectedMemberId = '';
		}
	}

	async function loadMessages(id: string) {
		const request = ++messageRequest;
		messageError = '';
		messages = [];
		if (!id) {
			isLoadingMessages = false;
			return;
		}
		isLoadingMessages = true;
		try {
			const result = await listDmMessages(id);
			if (request !== messageRequest) return;
			messages = result;
			await scrollToLatest();
		} catch (error) {
			if (request !== messageRequest) return;
			messageError = apiErrorMessage(error, 'dms.loadError');
		} finally {
			if (request === messageRequest) isLoadingMessages = false;
		}
	}

	function setSelectedConversation(nextId: string) {
		if (nextId === selectedConversationId) return;
		selectedConversationId = nextId;
		draft = '';
	}

	async function refresh() {
		isLoading = true;
		loadError = '';
		try {
			const [loadedConversations] = await Promise.all([listDms(), loadMembers()]);
			conversations = loadedConversations;
			if (conversations.every((conversation) => conversation.id !== selectedConversationId)) {
				setSelectedConversation(conversations[0]?.id ?? '');
			}
			if (selectedConversationId) await loadMessages(selectedConversationId);
		} catch (error) {
			loadError = apiErrorMessage(error, 'dms.loadError');
		} finally {
			isLoading = false;
		}
	}

	async function selectConversation(id: string) {
		if (id === selectedConversationId) return;
		setSelectedConversation(id);
		sendError = '';
		await loadMessages(id);
	}

	async function openConversation() {
		if (!selectedMemberId || isOpening) return;
		isOpening = true;
		loadError = '';
		try {
			const opened = await openDm(selectedMemberId);
			const existing = conversations.find((conversation) => conversation.id === opened.id);
			const item: DmConversation = existing ?? {
				id: opened.id,
				peerId: opened.peerId,
				peerName: opened.peerName,
				peerAvatarUrl: opened.peerAvatarUrl,
				lastMessagePreview: null,
				lastMessageAt: null,
				updatedAt: opened.createdAt
			};
			conversations = [
				item,
				...conversations.filter((conversation) => conversation.id !== opened.id)
			];
			setSelectedConversation(opened.id);
			selectedMemberId = '';
			sendError = '';
			await loadMessages(opened.id);
		} catch (error) {
			loadError = apiErrorMessage(error, 'dms.loadError');
		} finally {
			isOpening = false;
		}
	}

	async function sendMessage() {
		const conversationId = selectedConversationId;
		const content = draft.trim();
		if (!conversationId || !content || isSending) return;
		isSending = true;
		sendError = '';
		try {
			const message = await sendDmMessage(conversationId, content);
			conversations = conversations.map((conversation) =>
				conversation.id === conversationId
					? {
							...conversation,
							lastMessagePreview: message.content,
							lastMessageAt: message.createdAt,
							updatedAt: message.createdAt
						}
					: conversation
			);
			if (selectedConversationId !== conversationId) return;
			messageRequest += 1;
			isLoadingMessages = false;
			messages = [...messages, message];
			draft = '';
			await scrollToLatest();
		} catch (error) {
			sendError = apiErrorMessage(error, 'dms.sendError');
		} finally {
			isSending = false;
		}
	}

	function onComposerKeydown(event: KeyboardEvent) {
		if (event.key !== 'Enter' || event.shiftKey) return;
		event.preventDefault();
		void sendMessage();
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
</script>

<svelte:head><title>Mensagens diretas · Flora</title></svelte:head>

<div class="flex h-full flex-col gap-4 p-6">
	<div>
		<h1 class="text-2xl font-bold tracking-tight">{t['dms.title']}</h1>
	</div>

	{#if loadError}
		<div
			class="rounded-md border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive"
			role="alert"
		>
			{loadError}
		</div>
	{/if}

	<div class="grid min-h-0 flex-1 gap-4 lg:grid-cols-[300px_minmax(0,1fr)]">
		<section class="flex min-h-0 flex-col rounded-md border bg-card">
			<div class="border-b p-3">
				<Label for="dm-member">{t['dms.newConversation']}</Label>
				<div class="mt-2 flex gap-2">
					<select
						id="dm-member"
						class="h-9 min-w-0 flex-1 rounded-md border bg-background px-3 text-sm"
						bind:value={selectedMemberId}
						aria-label={t['dms.selectMember']}
						disabled={isLoading || isOpening || members.length === 0}
					>
						<option value="">{t['dms.selectMember']}</option>
						{#each members as member (member.userId)}
							<option value={member.userId}>{member.displayName || member.email}</option>
						{/each}
					</select>
					<Button onclick={openConversation} disabled={!selectedMemberId || isOpening}>
						{t['dms.open']}
					</Button>
				</div>
			</div>
			<div class="flex-1 overflow-y-auto p-2">
				{#if isLoading}
					<p class="p-2 text-sm text-muted-foreground">{t['dms.loading']}</p>
				{:else if conversations.length === 0}
					<p class="p-2 text-sm text-muted-foreground">{t['dms.emptyList']}</p>
				{:else}
					<div class="space-y-1">
						{#each conversations as conversation (conversation.id)}
							<button
								type="button"
								class="flex w-full items-start gap-3 rounded-md px-3 py-2 text-left text-sm transition-colors {selectedConversationId ===
								conversation.id
									? 'bg-primary/10 text-foreground'
									: 'hover:bg-muted'}"
								onclick={() => selectConversation(conversation.id)}
							>
								<span
									class="flex size-8 shrink-0 items-center justify-center overflow-hidden rounded-full bg-muted text-xs font-medium text-muted-foreground"
									aria-hidden="true"
								>
									{#if conversation.peerAvatarUrl}
										<img src={conversation.peerAvatarUrl} alt="" class="size-full object-cover" />
									{:else}
										{authorInitials(conversation.peerName, conversation.peerId)}
									{/if}
								</span>
								<span class="min-w-0 flex-1">
									<span class="flex items-baseline justify-between gap-2">
										<span class="truncate font-medium">{conversation.peerName}</span>
										<span class="shrink-0 text-xs text-muted-foreground">
											{formatTimestamp(conversation.lastMessageAt ?? conversation.updatedAt)}
										</span>
									</span>
									<span class="mt-0.5 block truncate text-xs text-muted-foreground">
										{conversation.lastMessagePreview ?? ''}
									</span>
								</span>
							</button>
						{/each}
					</div>
				{/if}
			</div>
		</section>

		<section class="min-h-0 rounded-md border bg-background">
			<div class="flex h-full min-h-0 flex-col">
				<div class="flex items-center gap-3 border-b px-4 py-3">
					{#if selectedConversation}
						<span
							class="flex size-8 shrink-0 items-center justify-center overflow-hidden rounded-full bg-muted text-xs font-medium text-muted-foreground"
							aria-hidden="true"
						>
							{#if selectedConversation.peerAvatarUrl}
								<img
									src={selectedConversation.peerAvatarUrl}
									alt=""
									class="size-full object-cover"
								/>
							{:else}
								{authorInitials(selectedConversation.peerName, selectedConversation.peerId)}
							{/if}
						</span>
						<h2 class="font-semibold">{selectedConversation.peerName}</h2>
					{:else}
						<h2 class="font-semibold">{t['dms.chooseConversation']}</h2>
					{/if}
				</div>

				<div class="min-h-0 flex-1 overflow-y-auto p-4" bind:this={messagesPanel}>
					{#if !selectedConversation}
						<p class="text-sm text-muted-foreground">{t['dms.chooseConversation']}</p>
					{:else if isLoadingMessages}
						<p class="text-sm text-muted-foreground">{t['dms.loading']}</p>
					{:else if messageError}
						<p class="text-sm text-destructive" role="alert">{messageError}</p>
					{:else if messages.length === 0}
						<p class="text-sm text-muted-foreground">{t['dms.noMessages']}</p>
					{:else}
						<div class="space-y-3">
							{#each messages as message (message.id)}
								<article class="rounded-md border bg-card px-3 py-2">
									<div class="flex items-baseline justify-between gap-2">
										<p class="text-sm font-medium">
											{formatAuthorName(message.senderName, message.senderId)}
										</p>
										<time class="text-xs text-muted-foreground" datetime={message.createdAt}>
											{formatTimestamp(message.createdAt)}
										</time>
									</div>
									<p class="mt-1 text-sm whitespace-pre-wrap">{message.content}</p>
								</article>
							{/each}
						</div>
					{/if}
				</div>

				<form
					class="border-t p-3"
					onsubmit={(event) => {
						event.preventDefault();
						void sendMessage();
					}}
				>
					{#if sendError}
						<p class="mb-2 text-sm text-destructive" role="alert">{sendError}</p>
					{/if}
					<div class="flex items-end gap-2">
						<textarea
							class="min-h-10 flex-1 resize-none rounded-md border bg-background px-3 py-2 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
							rows="2"
							bind:value={draft}
							placeholder={t['dms.placeholder']}
							aria-label={t['dms.placeholder']}
							disabled={!selectedConversation || isSending}
							onkeydown={onComposerKeydown}></textarea>
						<Button type="submit" disabled={!selectedConversation || !draft.trim() || isSending}>
							{t['dms.send']}
						</Button>
					</div>
				</form>
			</div>
		</section>
	</div>
</div>
