<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { SvelteMap, SvelteSet } from 'svelte/reactivity';
	import {
		applyDmMessageBuffers,
		fetchDmCatchUp,
		mergeDmMessages,
		prependDmMessages
	} from '$lib/utils/dmMessages';
	import { goto } from '$app/navigation';
	import {
		listDms,
		openDm,
		listDmMessages,
		sendDmMessage,
		editDmMessage,
		deleteDmMessage,
		markDmRead,
		getDmPresence,
		uploadDmAttachment,
		downloadDmAttachment,
		toDmMessage,
		type DmConversation,
		type DmMessage
	} from '$lib/api/dms';
	import { wsClient, type WsDmMessagePayload } from '$lib/api/websocket';
	import { fetchOrganizationMembers } from '$lib/api/roles';
	import { authState } from '$lib/state/AuthState.svelte';
	import { permissionStore } from '$lib/state/PermissionStore.svelte';
	import { dmUnreadStore } from '$lib/state/DmUnreadStore.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Label } from '$lib/components/ui/label';
	import { apiErrorMessage, format, t } from '$lib/i18n';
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
	let hasOlderMessages = $state(false);
	let isLoadingOlder = $state(false);
	let olderSeq = 0;
	let catchUpDeferredFor = '';
	let isOpening = $state(false);
	let isSending = $state(false);
	let pendingAttachment = $state<File | null>(null);
	let loadError = $state('');
	let messageError = $state('');
	let sendError = $state('');
	let editingMessageId = $state<string | null>(null);
	let editDraft = $state('');
	let confirmingDeleteId = $state<string | null>(null);
	let isSavingMessage = $state(false);
	let isDeletingMessage = $state(false);
	let messageActionError = $state('');
	let messagesPanel = $state<HTMLElement | null>(null);
	let peerOnline = $state<boolean | null>(null);
	let messageRequest = 0;
	let pendingDmUpdates = new SvelteMap<string, DmMessage>();
	let pendingDmDeletes = new SvelteSet<string>();

	const selectedConversation = $derived(
		conversations.find((conversation) => conversation.id === selectedConversationId) ?? null
	);

	function currentUserId(): string | null {
		const id = authState.user?.id;
		return typeof id === 'string' ? id : null;
	}

	// 184: DM write affordances follow the same permission lists the server
	// enforces (UX only; server stays authoritative, fail-closed on load).
	const canPostDms = $derived(
		permissionStore.has('message:write') ||
			permissionStore.has('channel:write') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);
	const canEditDms = $derived(
		permissionStore.has('message:edit') ||
			permissionStore.has('message:write') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);
	const canDeleteDms = $derived(
		permissionStore.has('message:delete') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);
	const canAttachDms = $derived(
		permissionStore.has('file:write') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);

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

	function isOwnMessage(message: DmMessage): boolean {
		const id = currentUserId();
		return Boolean(id) && message.senderId === id;
	}

	// 184: per-message action visibility = authorship AND the permission list.
	function canEditMessage(message: DmMessage): boolean {
		return isOwnMessage(message) && canEditDms;
	}

	function canDeleteMessage(message: DmMessage): boolean {
		return isOwnMessage(message) && canDeleteDms;
	}

	function isEdited(message: DmMessage): boolean {
		return message.updatedAt !== message.createdAt;
	}

	function editLabel(message: DmMessage): string {
		return format('chat.editFor', {
			author: formatAuthorName(message.senderName, message.senderId)
		});
	}

	function deleteLabel(message: DmMessage): string {
		return format('chat.deleteFor', {
			author: formatAuthorName(message.senderName, message.senderId)
		});
	}

	function startEditing(message: DmMessage) {
		messageActionError = '';
		confirmingDeleteId = null;
		editingMessageId = message.id;
		editDraft = message.content;
	}

	function cancelEditing() {
		editingMessageId = null;
		editDraft = '';
	}

	async function saveEdit(message: DmMessage) {
		const content = editDraft.trim();
		if (!content || isSavingMessage || !canEditMessage(message)) return;
		const conversationId = message.conversationId;
		const isLatest = messages.at(-1)?.id === message.id;
		isSavingMessage = true;
		messageActionError = '';
		try {
			const updated = await editDmMessage(conversationId, message.id, content);
			if (selectedConversationId !== conversationId) {
				editingMessageId = null;
				editDraft = '';
				return;
			}
			messages = messages.map((item) => (item.id === updated.id ? updated : item));
			conversations = conversations.map((conversation) =>
				isLatest && conversation.id === conversationId
					? {
							...conversation,
							lastMessagePreview: updated.content,
							lastMessageAt: updated.updatedAt,
							updatedAt: updated.updatedAt
						}
					: conversation
			);
			editingMessageId = null;
			editDraft = '';
		} catch (error) {
			if (selectedConversationId === conversationId) {
				messageActionError = apiErrorMessage(error, 'error.editMessage');
			}
		} finally {
			isSavingMessage = false;
		}
	}

	function startDelete(message: DmMessage) {
		messageActionError = '';
		editingMessageId = null;
		editDraft = '';
		confirmingDeleteId = message.id;
	}

	function cancelDelete() {
		confirmingDeleteId = null;
	}

	async function confirmDelete(message: DmMessage) {
		if (isDeletingMessage || !canDeleteMessage(message)) return;
		const conversationId = message.conversationId;
		isDeletingMessage = true;
		messageActionError = '';
		try {
			await deleteDmMessage(conversationId, message.id);
			if (selectedConversationId !== conversationId) {
				confirmingDeleteId = null;
				return;
			}
			const remaining = messages.filter((item) => item.id !== message.id);
			messages = remaining;
			const last = remaining.at(-1) ?? null;
			conversations = conversations.map((conversation) =>
				conversation.id === conversationId
					? {
							...conversation,
							lastMessagePreview: last?.content ?? null,
							lastMessageAt: last?.updatedAt ?? null,
							updatedAt: last?.updatedAt ?? conversation.updatedAt
						}
					: conversation
			);
			confirmingDeleteId = null;
		} catch (error) {
			if (selectedConversationId === conversationId) {
				messageActionError = apiErrorMessage(error, 'error.deleteMessage');
			}
		} finally {
			isDeletingMessage = false;
		}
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

	async function didLoadMessages(id: string): Promise<boolean> {
		const request = ++messageRequest;
		olderSeq += 1;
		isLoadingOlder = false;
		// A fresh load supersedes any deferred catch-up: this load is the resync.
		catchUpDeferredFor = '';
		messageError = '';
		pendingDmUpdates = new SvelteMap();
		pendingDmDeletes = new SvelteSet();
		messages = [];
		hasOlderMessages = false;
		if (!id) {
			isLoadingMessages = false;
			return false;
		}
		isLoadingMessages = true;
		try {
			const result = await listDmMessages(id);
			if (request !== messageRequest) return false;
			hasOlderMessages = result.length >= DM_PAGE_SIZE;
			const pendingForConversation = messages.filter((item) => item.conversationId === id);
			const merged = mergeDmMessages(
				result,
				pendingForConversation,
				pendingDmUpdates,
				pendingDmDeletes
			);
			const hasPending = pendingDmUpdates.size > 0 || pendingDmDeletes.size > 0;
			pendingDmUpdates = new SvelteMap();
			pendingDmDeletes = new SvelteSet();
			messages = merged;
			if (hasPending) {
				const last = merged.at(-1) ?? null;
				conversations = conversations.map((conversation) =>
					conversation.id === id
						? {
								...conversation,
								lastMessagePreview: last?.content ?? null,
								lastMessageAt: last?.updatedAt ?? null,
								updatedAt: last?.updatedAt ?? conversation.updatedAt
							}
						: conversation
				);
			}
			await scrollToLatest();
			return true;
		} catch (error) {
			if (request !== messageRequest) return false;
			messageError = apiErrorMessage(error, 'dms.loadError');
			return false;
		} finally {
			if (request === messageRequest) isLoadingMessages = false;
		}
	}

	const DM_PAGE_SIZE = 50;

	// Applies buffered realtime updates/deletes to the visible list and
	// resyncs the conversation preview when anything was applied.
	function drainPendingBuffers(conversationId: string) {
		if (pendingDmUpdates.size === 0 && pendingDmDeletes.size === 0) return;
		messages = applyDmMessageBuffers(messages, pendingDmUpdates, pendingDmDeletes);
		pendingDmUpdates.clear();
		pendingDmDeletes.clear();
		const last = messages.at(-1) ?? null;
		conversations = conversations.map((conversation) =>
			conversation.id === conversationId
				? {
						...conversation,
						lastMessagePreview: last?.content ?? null,
						lastMessageAt: last?.updatedAt ?? null,
						updatedAt: last?.updatedAt ?? conversation.updatedAt
					}
				: conversation
		);
	}

	async function loadOlderMessages() {
		const conversationId = selectedConversationId;
		const first = messages[0];
		if (!conversationId || !first || isLoadingOlder || !hasOlderMessages) return;
		// Dedicated token: `messageRequest` is bumped by sends and fresh loads,
		// which must not strand `isLoadingOlder` in its finally guard.
		const request = ++olderSeq;
		isLoadingOlder = true;
		messageActionError = '';
		try {
			const older = await listDmMessages(conversationId, undefined, DM_PAGE_SIZE, first.id);
			if (request !== olderSeq || selectedConversationId !== conversationId) return;
			// Capture scroll after the await, immediately before the prepend,
			// so in-flight appends/edits don't skew the restoration delta.
			const panel = messagesPanel;
			const previousScrollHeight = panel?.scrollHeight ?? 0;
			const previousScrollTop = panel?.scrollTop ?? 0;
			const prepended = applyDmMessageBuffers(
				prependDmMessages(messages, older),
				pendingDmUpdates,
				pendingDmDeletes
			);
			pendingDmUpdates.clear();
			pendingDmDeletes.clear();
			messages = prepended;
			hasOlderMessages = older.length >= DM_PAGE_SIZE;
			await tick();
			if (panel && selectedConversationId === conversationId) {
				panel.scrollTop = panel.scrollHeight - previousScrollHeight + previousScrollTop;
			}
			// Drain anything buffered during the await tick() window. The
			// token/selection recheck matches the scroll restore above; the
			// drain itself is synchronous, so no handler can interleave
			// after it before the finally below runs.
			if (request === olderSeq && selectedConversationId === conversationId) {
				drainPendingBuffers(conversationId);
			}
		} catch (error) {
			if (request !== olderSeq || selectedConversationId !== conversationId) return;
			const panel = messagesPanel;
			const previousScrollHeight = panel?.scrollHeight ?? 0;
			const previousScrollTop = panel?.scrollTop ?? 0;
			messageActionError = apiErrorMessage(error, 'dms.loadOlderError');
			await tick();
			if (panel && selectedConversationId === conversationId) {
				panel.scrollTop = previousScrollTop + (panel.scrollHeight - previousScrollHeight);
			}
			if (request === olderSeq && selectedConversationId === conversationId) {
				drainPendingBuffers(conversationId);
			}
		} finally {
			if (request === olderSeq) {
				isLoadingOlder = false;
				if (catchUpDeferredFor === conversationId && selectedConversationId === conversationId) {
					catchUpDeferredFor = '';
					void catchUpConversation(conversationId);
				}
			}
		}
	}

	// Monotonic guard: a REST snapshot must never overwrite a newer live
	// presence event (or a newer snapshot) that resolved while it was in flight.
	let presenceRequestSeq = 0;

	async function refreshPresence(conversationId: string) {
		if (selectedConversationId !== conversationId) return;
		const peerId = conversations.find((conversation) => conversation.id === conversationId)?.peerId;
		if (!peerId) return;
		const request = ++presenceRequestSeq;
		try {
			const snapshot = await getDmPresence(conversationId);
			if (
				request === presenceRequestSeq &&
				selectedConversationId === conversationId &&
				selectedConversation?.peerId === peerId
			) {
				peerOnline = snapshot.online;
			}
		} catch {
			// Best-effort snapshot: real-time edge events may still arrive.
		}
	}

	function setSelectedConversation(nextId: string) {
		if (nextId === selectedConversationId) return;
		selectedConversationId = nextId;
		catchUpDeferredFor = '';
		pendingAttachment = null;
		peerOnline = null;
		draft = '';
		editingMessageId = null;
		editDraft = '';
		confirmingDeleteId = null;
		messageActionError = '';
		if (nextId) void refreshPresence(nextId);
	}

	async function refresh() {
		isLoading = true;
		loadError = '';
		try {
			const [loadedConversations] = await Promise.all([listDms(), loadMembers()]);
			conversations = loadedConversations;
			dmUnreadStore.setFromConversations(conversations);
			if (conversations.every((conversation) => conversation.id !== selectedConversationId)) {
				setSelectedConversation(conversations[0]?.id ?? '');
			} else if (selectedConversationId) {
				void refreshPresence(selectedConversationId);
			}
			if (selectedConversationId) await didLoadMessages(selectedConversationId);
		} catch (error) {
			loadError = apiErrorMessage(error, 'dms.loadError');
		} finally {
			isLoading = false;
		}
	}

	async function markConversationRead(id: string) {
		try {
			await markDmRead(id);
			conversations = conversations.map((conversation) =>
				conversation.id === id ? { ...conversation, unreadCount: 0 } : conversation
			);
			dmUnreadStore.setFromConversations(conversations);
		} catch {
			// Leitura é best-effort: falha não bloqueia as mensagens nem mostra banner.
		}
	}

	function handleIncomingDm(conversationId: string, payload: WsDmMessagePayload) {
		if (conversations.every((conversation) => conversation.id !== conversationId)) return;
		const message = toDmMessage(payload);
		const isSelected = selectedConversationId === conversationId;
		conversations = conversations.map((conversation) => {
			if (conversation.id !== conversationId) return conversation;
			return {
				...conversation,
				lastMessagePreview: message.content,
				lastMessageAt: message.createdAt,
				updatedAt: message.createdAt,
				unreadCount:
					isSelected || message.senderId === currentUserId()
						? conversation.unreadCount
						: conversation.unreadCount + 1
			};
		});
		if (!isSelected) {
			dmUnreadStore.setFromConversations(conversations);
			return;
		}
		if (messages.every((item) => item.id !== message.id)) {
			messages = [...messages, message];
			void scrollToLatest();
		}
		if (message.senderId !== currentUserId()) {
			void markConversationRead(conversationId);
		}
	}

	function handleUpdatedDm(conversationId: string, payload: WsDmMessagePayload) {
		if (selectedConversationId !== conversationId) return;
		if (conversations.every((conversation) => conversation.id !== conversationId)) return;
		const message = toDmMessage(payload);
		if (isLoadingMessages || isLoadingOlder) {
			pendingDmUpdates.set(message.id, message);
			return;
		}
		messages = messages.map((item) => (item.id === message.id ? message : item));
		const isLatest = messages.at(-1)?.id === message.id;
		if (isLatest) {
			conversations = conversations.map((conversation) =>
				conversation.id === conversationId
					? {
							...conversation,
							lastMessagePreview: message.content,
							lastMessageAt: message.updatedAt,
							updatedAt: message.updatedAt
						}
					: conversation
			);
		}
	}

	function handleDeletedDm(conversationId: string, payload: WsDmMessagePayload) {
		if (selectedConversationId !== conversationId) return;
		if (conversations.every((conversation) => conversation.id !== conversationId)) return;
		const message = toDmMessage(payload);
		if (isLoadingMessages || isLoadingOlder) {
			pendingDmDeletes.add(message.id);
			return;
		}
		const remaining = messages.filter((item) => item.id !== message.id);
		if (remaining.length === messages.length) return;
		messages = remaining;
		const last = remaining.at(-1) ?? null;
		conversations = conversations.map((conversation) =>
			conversation.id === conversationId
				? {
						...conversation,
						lastMessagePreview: last?.content ?? null,
						lastMessageAt: last?.updatedAt ?? null,
						updatedAt: last?.updatedAt ?? conversation.updatedAt
					}
				: conversation
		);
	}

	$effect(() => {
		const conversationId = selectedConversationId;
		if (!conversationId) return;
		wsClient.subscribeDm(conversationId);
		return () => {
			wsClient.unsubscribeDm(conversationId);
		};
	});

	$effect(() => {
		return wsClient.onDmMessage(handleIncomingDm);
	});

	$effect(() => {
		return wsClient.onDmUpdate(handleUpdatedDm);
	});

	$effect(() => {
		return wsClient.onDmDelete(handleDeletedDm);
	});

	async function catchUpConversation(conversationId: string) {
		if (!conversationId || selectedConversationId !== conversationId) return;
		if (isLoadingOlder) {
			// A load-older prepend is in flight: defer instead of racing the
			// shared buffers (its finally re-triggers this catch-up once).
			catchUpDeferredFor = conversationId;
			return;
		}
		const lastId = messages.at(-1)?.id;
		if (!lastId || isLoadingMessages) return;
		isLoadingMessages = true;
		try {
			const merged = await fetchDmCatchUp(
				lastId,
				(after) => listDmMessages(conversationId, after, 100),
				() => messages,
				() => ({ updates: pendingDmUpdates, deletes: pendingDmDeletes }),
				() => selectedConversationId === conversationId
			);
			if (selectedConversationId !== conversationId) return;
			if (merged.length === messages.length) return;
			messages = merged;
			const last = merged.at(-1) ?? null;
			conversations = conversations.map((conversation) =>
				conversation.id === conversationId
					? {
							...conversation,
							lastMessagePreview: last?.content ?? null,
							lastMessageAt: last?.updatedAt ?? null,
							updatedAt: last?.updatedAt ?? conversation.updatedAt
						}
					: conversation
			);
			if (last && last.senderId !== currentUserId()) {
				void markConversationRead(conversationId);
			}
			void scrollToLatest();
		} catch {
			// Catch-up é best-effort: falha não bloqueia a conversa.
		} finally {
			if (selectedConversationId === conversationId) {
				pendingDmUpdates.clear();
				pendingDmDeletes.clear();
				isLoadingMessages = false;
			}
		}
	}

	$effect(() => {
		// Catch-up fires on WS (re)connect: presence events are best-effort and
		// never replayed, so the REST snapshot must be resynced here too.
		return wsClient.onDmCatchup((conversationId) => {
			void catchUpConversation(conversationId);
			void refreshPresence(conversationId);
		});
	});

	$effect(() => {
		return wsClient.onPresence((userId, online) => {
			if (!selectedConversation || userId !== selectedConversation.peerId) return;
			// Invalidate any in-flight snapshot: this event is newer.
			presenceRequestSeq += 1;
			peerOnline = online;
		});
	});

	async function selectConversation(id: string) {
		if (id === selectedConversationId) {
			await markConversationRead(id);
			return;
		}
		setSelectedConversation(id);
		sendError = '';
		if (await didLoadMessages(id)) await markConversationRead(id);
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
				updatedAt: opened.createdAt,
				unreadCount: 0
			};
			conversations = [
				item,
				...conversations.filter((conversation) => conversation.id !== opened.id)
			];
			dmUnreadStore.setFromConversations(conversations);
			setSelectedConversation(opened.id);
			selectedMemberId = '';
			sendError = '';
			if (await didLoadMessages(opened.id)) await markConversationRead(opened.id);
		} catch (error) {
			loadError = apiErrorMessage(error, 'dms.loadError');
		} finally {
			isOpening = false;
		}
	}

	async function sendMessage() {
		const conversationId = selectedConversationId;
		const content = draft.trim();
		if (!canPostDms || !conversationId || !content || isSending) return;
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
			if (isLoadingMessages) {
				messages = applyDmMessageBuffers(messages, pendingDmUpdates, pendingDmDeletes);
				pendingDmUpdates.clear();
				pendingDmDeletes.clear();
			}
			messageRequest += 1;
			isLoadingMessages = false;
			if (messages.every((item) => item.id !== message.id)) {
				messages = [...messages, message];
			}
			if (pendingAttachment) {
				const file = pendingAttachment;
				pendingAttachment = null;
				try {
					const withAttachment = await uploadDmAttachment(conversationId, message.id, file);
					messages = messages.map((item) =>
						item.id === withAttachment.id ? withAttachment : item
					);
				} catch (error) {
					sendError = apiErrorMessage(error, 'dms.attachmentError');
				}
			}
			draft = '';
			await scrollToLatest();
		} catch (error) {
			sendError = apiErrorMessage(error, 'dms.sendError');
		} finally {
			isSending = false;
		}
	}

	function onAttachmentSelected(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		pendingAttachment = input.files?.[0] ?? null;
		// Reset so selecting the same file again still fires `change`.
		input.value = '';
	}

	async function downloadAttachment(message: DmMessage) {
		if (!message.attachment) return;
		messageActionError = '';
		try {
			const blob = await downloadDmAttachment(message.conversationId, message.id);
			const url = URL.createObjectURL(blob);
			const anchor = document.createElement('a');
			anchor.href = url;
			anchor.download = message.attachment.name;
			document.body.append(anchor);
			anchor.click();
			anchor.remove();
			setTimeout(() => URL.revokeObjectURL(url), 0);
		} catch (error) {
			messageActionError = apiErrorMessage(error, 'dms.attachmentError');
		}
	}

	function onComposerKeydown(event: KeyboardEvent) {
		if (!canPostDms || event.key !== 'Enter' || event.shiftKey) return;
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
										<span class="flex min-w-0 items-center gap-2">
											<span class="truncate font-medium">{conversation.peerName}</span>
											{#if conversation.unreadCount > 0}
												<span
													role="status"
													class="shrink-0 rounded-full bg-primary px-2 text-xs font-medium text-primary-foreground"
													aria-label={format('dms.unreadCount', {
														count: conversation.unreadCount
													})}
												>
													{conversation.unreadCount}
												</span>
											{/if}
										</span>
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
						{#if peerOnline !== null}
							<span class="flex items-center gap-1 text-xs text-muted-foreground">
								<span
									class="size-2 rounded-full {peerOnline ? 'bg-flora-bright' : 'bg-muted'}"
									aria-hidden="true"
								></span>
								{peerOnline ? t['dms.online'] : t['dms.offline']}
							</span>
						{/if}
					{:else}
						<h2 class="font-semibold">{t['dms.chooseConversation']}</h2>
					{/if}
				</div>

				<div class="min-h-0 flex-1 overflow-y-auto p-4" bind:this={messagesPanel}>
					{#if messageActionError}
						<p class="mb-2 text-sm text-destructive" role="alert">{messageActionError}</p>
					{/if}
					{#if !selectedConversation}
						<p class="text-sm text-muted-foreground">{t['dms.chooseConversation']}</p>
					{:else if isLoadingMessages}
						<p class="text-sm text-muted-foreground">{t['dms.loading']}</p>
					{:else if messageError}
						<p class="text-sm text-destructive" role="alert">{messageError}</p>
					{:else if messages.length === 0}
						<p class="text-sm text-muted-foreground">{t['dms.noMessages']}</p>
					{:else}
						{#if hasOlderMessages}
							<div class="mb-3 flex justify-center">
								<Button
									type="button"
									variant="outline"
									size="sm"
									onclick={() => void loadOlderMessages()}
									aria-disabled={isLoadingOlder}
									aria-busy={isLoadingOlder}
								>
									{isLoadingOlder ? t['dms.loadingOlder'] : t['dms.loadOlder']}
								</Button>
							</div>
						{/if}
						<div class="space-y-3">
							{#each messages as message (message.id)}
								<article class="rounded-md border bg-card px-3 py-2" data-message-id={message.id}>
									<div class="flex items-baseline justify-between gap-2">
										<p class="text-sm font-medium">
											{formatAuthorName(message.senderName, message.senderId)}
										</p>
										<div class="flex items-center gap-2">
											{#if isEdited(message)}
												<span
													class="rounded bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground"
												>
													{t['chat.edited']}
												</span>
											{/if}
											<time class="text-xs text-muted-foreground" datetime={message.createdAt}>
												{formatTimestamp(message.createdAt)}
											</time>
										</div>
									</div>
									{#if editingMessageId === message.id}
										<form
											class="mt-2 space-y-2"
											onsubmit={(event) => {
												event.preventDefault();
												void saveEdit(message);
											}}
										>
											<textarea
												class="min-h-[60px] w-full resize-none rounded-md border bg-background px-3 py-2 text-sm focus:ring-1 focus:ring-primary/50 focus:outline-none"
												rows="2"
												bind:value={editDraft}
												placeholder={t['chat.editPlaceholder']}
												aria-label={t['chat.editPlaceholder']}
												disabled={isSavingMessage}></textarea>
											<div class="flex gap-2">
												<Button size="sm" type="submit" disabled={isSavingMessage}>
													{t['chat.save']}
												</Button>
												<Button
													size="sm"
													variant="outline"
													type="button"
													disabled={isSavingMessage}
													onclick={cancelEditing}
												>
													{t['chat.cancel']}
												</Button>
											</div>
										</form>
									{:else}
										<p class="mt-1 text-sm whitespace-pre-wrap">{message.content}</p>
										{#if message.attachment}
											<Button
												size="xs"
												variant="outline"
												class="mt-1"
												onclick={() => void downloadAttachment(message)}
											>
												{format('dms.downloadAttachment', { name: message.attachment.name })}
											</Button>
										{/if}
										{#if isOwnMessage(message) && (canEditDms || canDeleteDms)}
											<div class="mt-1 flex gap-1">
												{#if canEditMessage(message)}
													<Button
														size="xs"
														variant="ghost"
														aria-label={editLabel(message)}
														onclick={() => startEditing(message)}
													>
														{t['chat.edit']}
													</Button>
												{/if}
												{#if canDeleteMessage(message)}
													<Button
														size="xs"
														variant="ghost"
														class="text-destructive hover:bg-destructive/10 hover:text-destructive"
														aria-label={deleteLabel(message)}
														onclick={() => startDelete(message)}
													>
														{t['chat.delete']}
													</Button>
												{/if}
											</div>
										{/if}
									{/if}
									{#if confirmingDeleteId === message.id}
										<div
											class="mt-2 flex flex-wrap items-center gap-2 rounded-md border border-destructive/30 bg-destructive/5 px-2 py-1.5"
											role="group"
											aria-label={deleteLabel(message)}
										>
											<span class="text-xs text-destructive">{t['chat.deleteConfirm']}</span>
											<Button
												size="xs"
												variant="destructive"
												disabled={isDeletingMessage}
												onclick={() => void confirmDelete(message)}
											>
												{t['chat.deleteConfirm']}
											</Button>
											<Button
												size="xs"
												variant="outline"
												disabled={isDeletingMessage}
												onclick={cancelDelete}
											>
												{t['chat.cancel']}
											</Button>
										</div>
									{/if}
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
					{#if canAttachDms && canPostDms}
						<div class="mb-2 flex items-center gap-2">
							<label
								class="cursor-pointer text-xs font-medium text-muted-foreground hover:text-foreground"
							>
								<input
									type="file"
									class="sr-only"
									onchange={onAttachmentSelected}
									disabled={!selectedConversation || isSending || !canPostDms}
								/>
								{t['dms.attach']}
							</label>
							{#if pendingAttachment}
								<span class="max-w-40 truncate text-xs">{pendingAttachment.name}</span>
								<button
									type="button"
									class="text-xs text-destructive"
									onclick={() => (pendingAttachment = null)}
								>
									{t['dms.removeAttachment']}
								</button>
							{/if}
						</div>
					{/if}
					<div class="flex items-end gap-2">
						<textarea
							class="min-h-10 flex-1 resize-none rounded-md border bg-background px-3 py-2 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
							rows="2"
							bind:value={draft}
							placeholder={t['dms.placeholder']}
							aria-label={t['dms.placeholder']}
							disabled={!selectedConversation || isSending || !canPostDms}
							onkeydown={onComposerKeydown}></textarea>
						<Button
							type="submit"
							disabled={!selectedConversation || !canPostDms || !draft.trim() || isSending}
						>
							{t['dms.send']}
						</Button>
					</div>
				</form>
			</div>
		</section>
	</div>
</div>
