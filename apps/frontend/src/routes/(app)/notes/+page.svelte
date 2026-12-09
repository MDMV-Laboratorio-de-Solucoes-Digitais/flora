<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { ApiClient } from '$lib/api/client';
	import { authState } from '$lib/state/AuthState.svelte';
	import { permissionStore } from '$lib/state/PermissionStore.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { apiErrorMessage, t } from '$lib/i18n';
	import { renderMarkdown } from '$lib/utils/markdown';
	import { createNote, deleteNote, listNotes, updateNote, type Note } from '$lib/api/notes';

	type Workspace = { id: string; name: string };

	let workspaces = $state<Workspace[]>([]);
	let notes = $state<Note[]>([]);
	let selectedWorkspaceId = $state('');
	let selectedNoteId = $state('');
	let title = $state('');
	let content = $state('');
	let isLoading = $state(true);
	let isSaving = $state(false);
	let isConfirmingDelete = $state(false);
	let errorMessage = $state('');
	let successMessage = $state('');

	const preview = $derived(renderMarkdown(content));

	// 183: write affordances follow the caller's permissions (UX only);
	// lists mirror the backend any-of policies incl. admin fallbacks.
	const canWriteNotes = $derived(
		permissionStore.has('workspace:write') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);
	const canDeleteNotes = $derived(
		permissionStore.has('workspace:admin') || permissionStore.has('org:admin')
	);

	async function loadWorkspaces() {
		workspaces = await ApiClient.request<Workspace[]>('/api/v1/workspaces');
		if (!selectedWorkspaceId) {
			const stored = authState.workspaceId;
			const preferred = workspaces.find((workspace) => workspace.id === stored) ?? workspaces[0];
			if (preferred) {
				selectedWorkspaceId = preferred.id;
				authState.setWorkspace(preferred.id);
			}
		}
	}

	async function loadNotes() {
		if (!selectedWorkspaceId) {
			notes = [];
			return;
		}
		notes = await listNotes(selectedWorkspaceId);
		if (selectedNoteId && notes.every((note) => note.id !== selectedNoteId)) {
			newNote();
		}
	}

	async function refresh() {
		isLoading = true;
		errorMessage = '';
		try {
			await loadWorkspaces();
			await loadNotes();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'notes.loadError');
		} finally {
			isLoading = false;
		}
	}

	function selectNote(note: Note) {
		selectedNoteId = note.id;
		title = note.title;
		content = note.content;
		isConfirmingDelete = false;
		errorMessage = '';
		successMessage = '';
	}

	function newNote() {
		selectedNoteId = '';
		title = '';
		content = '';
		isConfirmingDelete = false;
		errorMessage = '';
		successMessage = '';
	}

	async function save() {
		if (isSaving || !selectedWorkspaceId || !title.trim()) return;
		isSaving = true;
		errorMessage = '';
		successMessage = '';
		try {
			const saved = selectedNoteId
				? await updateNote(selectedNoteId, title.trim(), content)
				: await createNote(selectedWorkspaceId, title.trim(), content);
			selectedNoteId = saved.id;
			successMessage = t['notes.saved'];
			await loadNotes();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'notes.saveError');
		} finally {
			isSaving = false;
		}
	}

	async function remove() {
		if (!selectedNoteId || isSaving) return;
		isSaving = true;
		errorMessage = '';
		successMessage = '';
		try {
			await deleteNote(selectedNoteId);
			newNote();
			successMessage = t['notes.deleted'];
			await loadNotes();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'notes.deleteError');
		} finally {
			isSaving = false;
		}
	}

	async function onWorkspaceChange(event: Event) {
		selectedWorkspaceId = (event.currentTarget as HTMLSelectElement).value;
		authState.setWorkspace(selectedWorkspaceId || null);
		newNote();
		isLoading = true;
		try {
			await loadNotes();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'notes.loadError');
		} finally {
			isLoading = false;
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
</script>

<svelte:head><title>Notas · Flora</title></svelte:head>

<div class="flex h-full flex-col gap-4 p-6">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<div>
			<h1 class="text-2xl font-bold tracking-tight">{t['notes.title']}</h1>
			<p class="text-sm text-muted-foreground">{t['notes.description']}</p>
		</div>
		<div class="flex items-center gap-2">
			<Label for="notes-workspace" class="sr-only">{t['notes.workspace']}</Label>
			<select
				id="notes-workspace"
				class="h-9 rounded-md border bg-background px-2 text-sm"
				value={selectedWorkspaceId}
				onchange={onWorkspaceChange}
			>
				{#each workspaces as workspace (workspace.id)}
					<option value={workspace.id}>{workspace.name}</option>
				{/each}
			</select>
			{#if canWriteNotes}
				<Button variant="outline" onclick={newNote}>{t['notes.new']}</Button>
			{/if}
		</div>
	</div>

	{#if errorMessage}
		<div
			role="alert"
			class="rounded-md border border-destructive/30 bg-destructive/5 px-3 py-2 text-sm text-destructive"
		>
			{errorMessage}
		</div>
	{/if}
	{#if successMessage}
		<div role="status" class="rounded-md border border-primary/30 bg-primary/5 px-3 py-2 text-sm">
			{successMessage}
		</div>
	{/if}

	{#if isLoading}
		<p class="text-sm text-muted-foreground">{t['notes.loading']}</p>
	{:else}
		<div class="grid min-h-0 flex-1 gap-4 lg:grid-cols-[280px_1fr]">
			<aside class="min-h-0 overflow-y-auto rounded-md border">
				{#if notes.length === 0}
					<p class="p-4 text-sm text-muted-foreground">{t['notes.empty']}</p>
				{:else}
					<ul class="divide-y">
						{#each notes as note (note.id)}
							<li>
								<button
									type="button"
									class="w-full px-3 py-2 text-left text-sm hover:bg-muted {note.id ===
									selectedNoteId
										? 'bg-muted font-medium'
										: ''}"
									onclick={() => selectNote(note)}
								>
									<span class="block truncate">{note.title}</span>
									<span class="block truncate text-xs text-muted-foreground"
										>{note.content.slice(0, 80)}</span
									>
								</button>
							</li>
						{/each}
					</ul>
				{/if}
			</aside>

			<section class="flex min-h-0 flex-col gap-3 rounded-md border p-4">
				<div class="space-y-1">
					<Label for="note-title">{t['notes.titleLabel']}</Label>
					<Input id="note-title" bind:value={title} maxlength={255} />
				</div>
				<div class="grid min-h-0 flex-1 gap-3 md:grid-cols-2">
					<div class="flex min-h-0 flex-col gap-1">
						<Label for="note-content">{t['notes.contentLabel']}</Label>
						<textarea
							id="note-content"
							class="min-h-60 flex-1 resize-none rounded-md border bg-background px-3 py-2 font-mono text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring"
							bind:value={content}
							maxlength={50_000}></textarea>
					</div>
					<div class="flex min-h-0 flex-col gap-1">
						<span class="text-sm font-medium">{t['notes.preview']}</span>
						<div
							class="note-preview min-h-60 flex-1 overflow-y-auto rounded-md border bg-muted/30 px-3 py-2 text-sm"
						>
							<!-- eslint-disable-next-line svelte/no-at-html-tags -- renderMarkdown escapes HTML before applying its fixed subset -->
							{@html preview}
						</div>
					</div>
				</div>
				<div class="flex items-center justify-between gap-2">
					<div class="flex gap-2">
						{#if canWriteNotes}
							<Button onclick={save} disabled={isSaving || !title.trim()}>{t['notes.save']}</Button>
						{/if}
						{#if selectedNoteId && canDeleteNotes}
							{#if isConfirmingDelete}
								<Button variant="destructive" onclick={remove} disabled={isSaving}
									>{t['notes.deleteConfirm']}</Button
								>
								<Button variant="outline" onclick={() => (isConfirmingDelete = false)}
									>{t['chat.cancel']}</Button
								>
							{:else}
								<Button variant="outline" onclick={() => (isConfirmingDelete = true)}
									>{t['notes.delete']}</Button
								>
							{/if}
						{/if}
					</div>
					<span class="text-xs text-muted-foreground">{content.length}/50000</span>
				</div>
			</section>
		</div>
	{/if}
</div>

<style>
	.note-preview :global(h1),
	.note-preview :global(h2),
	.note-preview :global(h3) {
		font-weight: 600;
		margin-block: 0.5rem;
	}
	.note-preview :global(ul) {
		list-style: disc;
		padding-inline-start: 1.25rem;
	}
	.note-preview :global(code) {
		font-family: ui-monospace, monospace;
		background: var(--muted);
		padding: 0 0.25rem;
		border-radius: 0.25rem;
	}
</style>
