<script lang="ts">
	import { messageStore } from '$lib/state/MessageStore.svelte';
	import { authState } from '$lib/state/AuthState.svelte';
	import { ApiClient } from '$lib/api/client';
	import { toMessage, type ApiMessage } from '$lib/api/mappers';
	import { wsClient } from '$lib/api/websocket';
	import { logger } from '$lib/utils/logger';
	import { Button } from '$lib/components/ui/button';
	import ThreadReply from './thread/ThreadReply.svelte';
	import { tick } from 'svelte';
	import { Send, Sparkles } from '@lucide/svelte';
	import { apiErrorMessage, format, t } from '$lib/i18n';
	import { authorInitials, formatAuthorName } from '$lib/utils/chatAuthor';
	import { canManageMessage, messageActionEndpoint } from '$lib/utils/chatActions';
	import { partitionThreadMessages } from '$lib/utils/threadMessages';
	import type { Message } from '$lib/types/models';

	let { channelId = '', canSend = true } = $props<{ channelId?: string; canSend?: boolean }>();

	let newMessage = $state('');
	let isSending = $state(false);
	let isLoading = $state(false);
	let loadError = $state('');
	let chatContainer = $state<HTMLElement>();
	let loadSeq = 0;

	let editingId = $state<string | null>(null);
	let editDraft = $state('');
	let confirmingDeleteId = $state<string | null>(null);
	let messageError = $state('');
	let messageStatus = $state('');
	let isSaving = $state(false);
	let isDeleting = $state(false);
	const currentUserId = $derived(typeof authState.user?.id === 'string' ? authState.user.id : null);
	const threads = $derived(partitionThreadMessages(messageStore.messages));

	async function scrollToBottom() {
		await tick();
		if (chatContainer) {
			chatContainer.scrollTop = chatContainer.scrollHeight;
		}
	}

	function updateLastKnownFromStore() {
		const msgs = messageStore.messages;
		wsClient.lastKnownMessageId = msgs.at(-1)?.id ?? null;
	}

	async function loadMessages(id: string) {
		editingId = null;
		confirmingDeleteId = null;
		messageError = '';
		messageStatus = '';
		if (!id) {
			loadSeq += 1;
			isLoading = false;
			loadError = '';
			messageStore.clear();
			wsClient.setActiveChannel(null);
			wsClient.lastKnownMessageId = null;
			return;
		}
		const seq = ++loadSeq;
		isLoading = true;
		loadError = '';
		try {
			const messages = await ApiClient.request<ApiMessage[]>(
				`/api/v1/channels/${id}/messages?limit=100`
			);
			if (seq !== loadSeq) return;
			// API returns newest-first by default; display chronologically.
			messageStore.setMessages(messages.toReversed().map((message) => toMessage(message)));
			updateLastKnownFromStore();
			wsClient.connect();
			wsClient.setActiveChannel(id);
			await scrollToBottom();
		} catch (error) {
			if (seq !== loadSeq) return;
			loadError = apiErrorMessage(error, 'error.loadMessages');
			logger.error('chat', 'Failed to fetch messages', { channelId: id }, error as Error);
			messageStore.clear();
			wsClient.lastKnownMessageId = null;
		} finally {
			if (seq === loadSeq) {
				isLoading = false;
			}
		}
	}

	$effect(() => {
		void loadMessages(channelId);
	});

	async function sendMessage() {
		if (!channelId || !newMessage.trim()) return;
		isSending = true;
		try {
			const created = await ApiClient.request<ApiMessage>(
				`/api/v1/channels/${channelId}/messages`,
				{
					method: 'POST',
					body: JSON.stringify({ content: newMessage.trim() })
				}
			);
			const mapped = toMessage(created);
			messageStore.upsertMessage(mapped);
			wsClient.lastKnownMessageId = mapped.id;
			newMessage = '';
			await scrollToBottom();
		} catch (error) {
			loadError = apiErrorMessage(error, 'error.sendMessage');
			logger.error('chat', 'Failed to send message', { channelId }, error as Error);
		} finally {
			isSending = false;
		}
	}

	async function onReplySent(createdApi: ApiMessage) {
		const mapped = toMessage(createdApi);
		messageStore.upsertMessage(mapped);
		wsClient.lastKnownMessageId = mapped.id;
		await scrollToBottom();
	}

	function editLabel(message: Message): string {
		return format('chat.editFor', {
			author: formatAuthorName(message.authorName, message.authorId)
		});
	}

	function deleteLabel(message: Message): string {
		return format('chat.deleteFor', {
			author: formatAuthorName(message.authorName, message.authorId)
		});
	}

	async function focusMessageControl(selector: string) {
		await tick();
		document.querySelector<HTMLElement>(selector)?.focus();
	}

	function startEditing(message: Message) {
		messageError = '';
		messageStatus = '';
		confirmingDeleteId = null;
		editingId = message.id;
		editDraft = message.content;
		void focusMessageControl(`#message-edit-${message.id}`);
	}

	function cancelEditing(message: Message) {
		editingId = null;
		editDraft = '';
		void focusMessageControl(`#message-edit-btn-${message.id}`);
	}

	async function saveEdit(message: Message) {
		const trimmed = editDraft.trim();
		if (!trimmed || trimmed === message.content.trim()) {
			cancelEditing(message);
			return;
		}
		isSaving = true;
		try {
			const updated = await ApiClient.request<ApiMessage>(
				messageActionEndpoint(channelId, message.id),
				{
					method: 'PATCH',
					body: JSON.stringify({ content: trimmed })
				}
			);
			messageStore.upsertMessage(toMessage(updated));
			editingId = null;
			editDraft = '';
			messageError = '';
			messageStatus = t['chat.savedMessage'];
			void focusMessageControl(`#message-edit-btn-${message.id}`);
		} catch (error) {
			messageError = apiErrorMessage(error, 'error.editMessage');
			logger.error(
				'chat',
				'Failed to edit message',
				{ channelId, messageId: message.id },
				error as Error
			);
			void focusMessageControl(`#message-edit-${message.id}`);
		} finally {
			isSaving = false;
		}
	}

	function startDelete(message: Message) {
		messageError = '';
		messageStatus = '';
		editingId = null;
		confirmingDeleteId = message.id;
	}

	function cancelDelete(message: Message) {
		confirmingDeleteId = null;
		void focusMessageControl(`#message-delete-btn-${message.id}`);
	}

	async function confirmDelete(message: Message) {
		isDeleting = true;
		try {
			await ApiClient.request<void>(messageActionEndpoint(channelId, message.id), {
				method: 'DELETE'
			});
			messageStore.removeMessage(message.id);
			confirmingDeleteId = null;
			messageError = '';
			messageStatus = t['chat.deletedMessage'];
			void focusMessageControl('#chat-messages');
		} catch (error) {
			messageError = apiErrorMessage(error, 'error.deleteMessage');
			logger.error(
				'chat',
				'Failed to delete message',
				{ channelId, messageId: message.id },
				error as Error
			);
		} finally {
			isDeleting = false;
		}
	}
</script>

<div class="relative flex h-full flex-col overflow-hidden bg-background">
	<div class="flex-1 overflow-y-auto" bind:this={chatContainer}>
		<div id="chat-messages" tabindex="-1" class="py-4 pb-8">
			{#if !channelId}
				<div
					class="mt-20 flex h-full flex-col items-center justify-center space-y-3 text-muted-foreground"
				>
					<p>{t['chat.selectChannel']}</p>
				</div>
			{:else if isLoading}
				<div class="mt-20 flex h-full items-center justify-center text-muted-foreground">
					{t['chat.loading']}
				</div>
			{:else if loadError}
				<div
					class="mx-6 mt-6 rounded-md border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive"
				>
					{loadError}
				</div>
			{:else}
				{#if messageError}
					<div
						role="alert"
						class="mx-6 mt-6 rounded-md border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive"
					>
						{messageError}
					</div>
				{/if}
				<div role="status" aria-live="polite" class="sr-only">{messageStatus}</div>
				{#each threads.roots as message (message.id)}
					<div
						class="group flex flex-col px-4 py-2 transition-colors hover:bg-muted/40 md:px-6"
						data-message-id={message.id}
					>
						<div class="flex gap-4">
							<div
								aria-hidden="true"
								class="flex h-10 w-10 shrink-0 items-center justify-center rounded-md border bg-secondary font-bold text-secondary-foreground"
							>
								{authorInitials(message.authorName, message.authorId)}
							</div>

							<div class="min-w-0 flex-1">
								<div class="mb-1 flex items-baseline space-x-2">
									<span class="text-[15px] font-semibold text-foreground">
										{formatAuthorName(message.authorName, message.authorId)}
									</span>
									<span class="text-xs text-muted-foreground"
										>{new Date(message.createdAt).toLocaleTimeString([], {
											hour: '2-digit',
											minute: '2-digit'
										})}</span
									>
									{#if message.isEdited}
										<span
											class="rounded bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground"
										>
											{t['chat.edited']}
										</span>
									{/if}
									{#if message.content.includes('[AI]')}
										<span
											class="inline-flex items-center gap-1 rounded bg-purple-100 px-1.5 py-0.5 text-[10px] font-medium text-purple-800 dark:bg-purple-900/30 dark:text-purple-300"
										>
											<Sparkles class="h-3 w-3" />
											{t['chat.aiBadge']}
										</span>
									{/if}
								</div>

								<div
									class="font-sans text-sm leading-relaxed whitespace-pre-wrap text-foreground/90"
								>
									{message.content.replace('[AI]', '')}
								</div>

								{#if canManageMessage(message, currentUserId)}
									{#if editingId === message.id}
										<form
											class="mt-2 space-y-2"
											onsubmit={(event) => {
												event.preventDefault();
												void saveEdit(message);
											}}
										>
											<textarea
												id={`message-edit-${message.id}`}
												bind:value={editDraft}
												aria-label={editLabel(message)}
												placeholder={t['chat.editPlaceholder']}
												class="min-h-[60px] w-full resize-none rounded-md border bg-background px-3 py-2 text-sm focus:ring-1 focus:ring-primary/50 focus:outline-none"
												disabled={isSaving}></textarea>
											<div class="flex gap-2">
												<Button size="sm" type="submit" disabled={isSaving}>
													{t['chat.save']}
												</Button>
												<Button
													size="sm"
													variant="outline"
													type="button"
													disabled={isSaving}
													onclick={() => cancelEditing(message)}
												>
													{t['chat.cancel']}
												</Button>
											</div>
										</form>
									{:else}
										<div
											class="mt-1 flex gap-1 opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100"
										>
											<Button
												id={`message-edit-btn-${message.id}`}
												size="xs"
												variant="ghost"
												aria-label={editLabel(message)}
												onclick={() => startEditing(message)}
											>
												{t['chat.edit']}
											</Button>
											<Button
												id={`message-delete-btn-${message.id}`}
												size="xs"
												variant="ghost"
												class="text-destructive hover:bg-destructive/10 hover:text-destructive"
												aria-label={deleteLabel(message)}
												onclick={() => startDelete(message)}
											>
												{t['chat.delete']}
											</Button>
										</div>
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
												aria-label={`${t['chat.deleteConfirm']}: ${formatAuthorName(message.authorName, message.authorId)}`}
												disabled={isDeleting}
												onclick={() => void confirmDelete(message)}
											>
												{t['chat.deleteConfirm']}
											</Button>
											<Button
												size="xs"
												variant="outline"
												disabled={isDeleting}
												onclick={() => cancelDelete(message)}
											>
												{t['chat.cancel']}
											</Button>
										</div>
									{/if}
								{/if}

								{#if (threads.repliesByParent.get(message.id)?.length ?? 0) > 0}
									<div class="mt-3 space-y-3 border-l-2 border-primary/20 pl-2">
										{#each threads.repliesByParent.get(message.id) ?? [] as reply (reply.id)}
											<div class="flex gap-3">
												<div
													aria-hidden="true"
													class="flex h-6 w-6 shrink-0 items-center justify-center rounded bg-secondary text-[10px] font-bold"
												>
													{authorInitials(reply.authorName, reply.authorId)}
												</div>
												<div class="flex-1">
													<div class="flex items-baseline space-x-2">
														<span class="text-sm font-semibold">
															{formatAuthorName(reply.authorName, reply.authorId)}
														</span>
														<span class="text-[10px] text-muted-foreground"
															>{new Date(reply.createdAt).toLocaleTimeString([], {
																hour: '2-digit',
																minute: '2-digit'
															})}</span
														>
														{#if reply.isEdited}
															<span
																class="rounded bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground"
															>
																{t['chat.edited']}
															</span>
														{/if}
													</div>
													<div class="mt-0.5 text-sm text-foreground/80">{reply.content}</div>
												</div>
											</div>
										{/each}
									</div>
								{/if}

								<div class="mt-2 opacity-0 transition-opacity group-hover:opacity-100">
									<ThreadReply
										parentMessageId={message.id}
										{channelId}
										onSent={onReplySent}
										{canSend}
									/>
								</div>
							</div>
						</div>
					</div>
				{/each}

				{#if threads.orphanReplies.length > 0}
					<section
						id="orphan-replies"
						aria-labelledby="orphan-replies-title"
						class="mx-4 mt-4 rounded-lg border border-dashed p-4 md:mx-6"
					>
						<h3 id="orphan-replies-title" class="text-sm font-semibold text-foreground">
							{t['chat.orphanRepliesTitle']}
						</h3>
						<p class="mt-1 text-xs text-muted-foreground">{t['chat.orphanRepliesHint']}</p>
						<ul class="mt-3 space-y-3">
							{#each threads.orphanReplies as reply (reply.id)}
								<li class="flex gap-3" data-orphan-reply-id={reply.id}>
									<div
										aria-hidden="true"
										class="flex h-6 w-6 shrink-0 items-center justify-center rounded bg-secondary text-[10px] font-bold"
									>
										{authorInitials(reply.authorName, reply.authorId)}
									</div>
									<div class="min-w-0 flex-1">
										<div class="flex flex-wrap items-baseline gap-2">
											<span class="text-sm font-semibold">
												{formatAuthorName(reply.authorName, reply.authorId)}
											</span>
											<span class="text-[10px] text-muted-foreground"
												>{new Date(reply.createdAt).toLocaleTimeString([], {
													hour: '2-digit',
													minute: '2-digit'
												})}</span
											>
											{#if reply.isEdited}
												<span
													class="rounded bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground"
												>
													{t['chat.edited']}
												</span>
											{/if}
										</div>
										<div class="mt-0.5 text-sm text-foreground/80">{reply.content}</div>
									</div>
								</li>
							{/each}
						</ul>
					</section>
				{/if}

				{#if messageStore.messages.length === 0}
					<div
						class="mt-20 flex h-full flex-col items-center justify-center space-y-4 text-muted-foreground"
					>
						<div class="flex h-12 w-12 items-center justify-center rounded-full bg-muted">
							<Send class="h-6 w-6 opacity-50" />
						</div>
						<p>{t['chat.empty']}</p>
					</div>
				{/if}
			{/if}
		</div>
	</div>

	<div class="bg-background px-4 pt-2 pb-6 md:px-6">
		<div
			class="relative flex flex-col rounded-lg border bg-background shadow-sm transition-all focus-within:ring-1 focus-within:ring-primary/50"
		>
			<textarea
				bind:value={newMessage}
				aria-label={channelId ? t['chat.writePlaceholder'] : t['chat.selectFirst']}
				placeholder={channelId ? t['chat.writePlaceholder'] : t['chat.selectFirst']}
				class="min-h-[60px] w-full resize-none scrollbar-thin bg-transparent px-4 py-3 text-sm placeholder:text-muted-foreground focus:outline-none"
				onkeydown={(event) => {
					if (!canSend || event.key !== 'Enter' || event.shiftKey) return;
					event.preventDefault();
					sendMessage();
				}}
				disabled={isSending || !channelId || !canSend}></textarea>

			<div class="flex items-center justify-end p-2 pt-0">
				<Button
					size="sm"
					onclick={sendMessage}
					disabled={isSending || !channelId || !canSend || !newMessage.trim()}
					class="h-8 gap-1.5 px-3"
				>
					<Send class="h-3.5 w-3.5" />
					{t['chat.send']}
				</Button>
			</div>
		</div>
	</div>
</div>
