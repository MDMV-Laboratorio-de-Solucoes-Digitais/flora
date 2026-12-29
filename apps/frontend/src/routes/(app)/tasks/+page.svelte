<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { ApiClient } from '$lib/api/client';
	import { fetchOrganizationMembers } from '$lib/api/roles';
	import { authState } from '$lib/state/AuthState.svelte';
	import { permissionStore } from '$lib/state/PermissionStore.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import KanbanBoard from '$lib/components/tasks/KanbanBoard.svelte';
	import {
		assigneePatchBody,
		statusPatchBody,
		statusPatchEndpoint,
		taskDeleteEndpoint
	} from '$lib/components/tasks/status-patch.svelte';
	import { tasksEndpoint } from '$lib/components/tasks/tasks-query';
	import { withImportAssignee } from '$lib/components/tasks/import-assignee';
	import type { BoardAssigneeOption, BoardTask } from '$lib/components/tasks/types';
	import { apiErrorMessage, format, t } from '$lib/i18n';

	type Workspace = { id: string; name: string };
	type ApiTask = BoardTask & {
		workspace_id: string;
		created_at: string;
	};

	let workspaces = $state<Workspace[]>([]);
	let tasks = $state<ApiTask[]>([]);
	let assigneeOptions = $state<BoardAssigneeOption[]>([]);
	let selectedWorkspaceId = $state<string>('');
	let selectedAssigneeFilter = $state<string>('');
	let importAssigneeId = $state<string>('');
	let title = $state('');
	let description = $state('');
	let shouldAssignToMe = $state(true);
	let isLoading = $state(true);
	let isSubmitting = $state(false);
	let isMutating = $state(false);
	let errorMessage = $state('');
	let successMessage = $state('');
	let isImporting = $state(false);
	let importInput = $state<HTMLInputElement>();
	let importJsonInput = $state<HTMLInputElement>();

	function currentUserId(): string | null {
		const id = authState.user?.id;
		return typeof id === 'string' ? id : null;
	}

	// 183: hide write affordances the server would deny (UX only; the
	// server remains authoritative). Lists mirror the backend any-of
	// policies incl. admin fallbacks. Fail-closed while permissions load.
	const canWriteTasks = $derived(
		permissionStore.has('task:write') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);
	// 186: reassigning to another user needs task:assign (or admin) — the
	// board select is hidden without it (server mirrors this exactly).
	const canAssignTasks = $derived(
		permissionStore.has('task:assign') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);
	const canDeleteTasks = $derived(
		permissionStore.has('task:delete') ||
			permissionStore.has('workspace:admin') ||
			permissionStore.has('org:admin')
	);

	async function loadMembersBestEffort() {
		let members: Awaited<ReturnType<typeof fetchOrganizationMembers>>;
		try {
			members = await fetchOrganizationMembers();
		} catch {
			members = [];
		}
		if (members.length > 0) {
			assigneeOptions = members.map((member) => ({
				id: member.userId,
				label: member.displayName || member.email
			}));
			return;
		}
		const uid = currentUserId();
		if (uid) {
			const rawName = authState.user?.name;
			const rawEmail = authState.user?.email;
			let fallbackLabel: string = t['tasks.you'];
			if (typeof rawName === 'string' && rawName.trim().length > 0) {
				fallbackLabel = rawName.trim();
			} else if (typeof rawEmail === 'string' && rawEmail.trim().length > 0) {
				fallbackLabel = rawEmail.trim();
			}
			assigneeOptions = [{ id: uid, label: fallbackLabel }];
		} else {
			assigneeOptions = [];
		}
	}

	async function loadWorkspaces() {
		workspaces = await ApiClient.request<Workspace[]>('/api/v1/workspaces');
		if (selectedWorkspaceId) return;
		const stored = authState.workspaceId;
		const preferred = workspaces.find((workspace) => workspace.id === stored) ?? workspaces[0];
		if (!preferred) return;
		selectedWorkspaceId = preferred.id;
		authState.setWorkspace(preferred.id);
	}

	async function loadTasks() {
		tasks = await ApiClient.request<ApiTask[]>(
			tasksEndpoint(selectedWorkspaceId, selectedAssigneeFilter || null)
		);
	}

	async function refresh() {
		isLoading = true;
		errorMessage = '';
		try {
			await Promise.all([loadWorkspaces(), loadMembersBestEffort()]);
			await loadTasks();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.loadTasks');
		} finally {
			isLoading = false;
		}
	}

	async function createTask() {
		if (!selectedWorkspaceId || !title.trim()) return;
		isSubmitting = true;
		errorMessage = '';
		successMessage = '';
		try {
			const body: Record<string, unknown> = {
				title: title.trim(),
				workspace_id: selectedWorkspaceId
			};
			if (description.trim()) body.description = description.trim();
			const uid = currentUserId();
			if (shouldAssignToMe && uid) body.assignee_id = uid;
			const created = await ApiClient.request<ApiTask>('/api/v1/tasks', {
				method: 'POST',
				body: JSON.stringify(body)
			});
			successMessage = format('tasks.created', { title: created.title });
			title = '';
			description = '';
			await loadTasks();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.createTask');
		} finally {
			isSubmitting = false;
		}
	}

	async function changeStatus(id: string, status: string): Promise<void> {
		const patch = statusPatchBody(status);
		if (!patch) {
			errorMessage = format('tasks.unsupportedStatus', { status });
			return;
		}
		errorMessage = '';
		isMutating = true;
		try {
			await ApiClient.request<ApiTask>(statusPatchEndpoint(id), {
				method: 'PATCH',
				body: patch.body
			});
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.changeTaskStatus');
			throw error_;
		} finally {
			isMutating = false;
		}
		try {
			await loadTasks();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.loadTasks');
		}
	}

	async function changeAssignee(id: string, assigneeId: string | null): Promise<void> {
		errorMessage = '';
		isMutating = true;
		try {
			await ApiClient.request<ApiTask>(statusPatchEndpoint(id), {
				method: 'PATCH',
				body: assigneePatchBody(assigneeId).body
			});
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.assignTask');
			throw error_;
		} finally {
			isMutating = false;
		}
		try {
			await loadTasks();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.loadTasks');
		}
	}

	async function deleteTask(task: BoardTask): Promise<void> {
		errorMessage = '';
		successMessage = '';
		isMutating = true;
		try {
			await ApiClient.request<void>(taskDeleteEndpoint(task.id), {
				method: 'DELETE'
			});
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.deleteTask');
			throw error_;
		} finally {
			isMutating = false;
		}
		successMessage = format('tasks.deleted', { title: task.title });
		try {
			await loadTasks();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.loadTasks');
		}
	}

	async function exportTasks() {
		if (!selectedWorkspaceId) return;
		errorMessage = '';
		successMessage = '';
		try {
			const blob = await ApiClient.downloadBlob(
				`/api/v1/tasks/export?workspace_id=${encodeURIComponent(selectedWorkspaceId)}`
			);
			const url = URL.createObjectURL(blob);
			const anchor = document.createElement('a');
			anchor.href = url;
			anchor.download = 'flora-tasks.csv';
			document.body.append(anchor);
			anchor.click();
			anchor.remove();
			setTimeout(() => URL.revokeObjectURL(url), 0);
			successMessage = t['tasks.exported'];
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.exportTasks');
		}
	}

	async function exportWorkspace() {
		if (!selectedWorkspaceId) return;
		errorMessage = '';
		successMessage = '';
		try {
			const blob = await ApiClient.downloadBlob(
				`/api/v1/workspaces/${encodeURIComponent(selectedWorkspaceId)}/export`
			);
			const url = URL.createObjectURL(blob);
			const anchor = document.createElement('a');
			anchor.href = url;
			anchor.download = `flora-workspace-${selectedWorkspaceId}-export.json`;
			document.body.append(anchor);
			anchor.click();
			anchor.remove();
			setTimeout(() => URL.revokeObjectURL(url), 0);
			successMessage = t['tasks.workspaceExported'];
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.exportWorkspace');
		}
	}

	async function importTasks(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file || !selectedWorkspaceId) return;
		isImporting = true;
		errorMessage = '';
		successMessage = '';
		try {
			const body = new FormData();
			body.append('workspace_id', selectedWorkspaceId);
			body.append('file', file, file.name);
			if (importAssigneeId) body.append('assignee_id', importAssigneeId);
			const summary = await ApiClient.request<{
				imported: number;
				skipped: number;
				errors: Array<{ line: number; message: string }>;
			}>('/api/v1/tasks/import', { method: 'POST', body });
			successMessage = format('tasks.imported', {
				imported: summary.imported,
				skipped: summary.skipped
			});
			if (summary.errors.length > 0) {
				errorMessage = summary.errors
					.slice(0, 3)
					.map((entry) => `L${entry.line}: ${entry.message}`)
					.join(' · ');
			}
			await loadTasks();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.importTasks');
		} finally {
			isImporting = false;
		}
	}

	async function importTasksJson(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file || !selectedWorkspaceId) return;
		isImporting = true;
		errorMessage = '';
		successMessage = '';
		try {
			let parsed: unknown;
			try {
				parsed = JSON.parse(await file.text()) as unknown;
			} catch {
				errorMessage = t['error.importTasksJsonInvalid'];
				return;
			}
			const items = Array.isArray(parsed) ? parsed : (parsed as { tasks?: unknown } | null)?.tasks;
			if (!Array.isArray(items)) {
				errorMessage = t['error.importTasksJsonInvalid'];
				return;
			}
			const summary = await ApiClient.request<{
				imported: number;
				skipped: number;
				errors: Array<{ line: number; message: string }>;
			}>('/api/v1/tasks/import/json', {
				method: 'POST',
				body: JSON.stringify({
					workspace_id: selectedWorkspaceId,
					tasks: withImportAssignee(items, importAssigneeId)
				})
			});
			successMessage = format('tasks.imported', {
				imported: summary.imported,
				skipped: summary.skipped
			});
			if (summary.errors.length > 0) {
				errorMessage = summary.errors
					.slice(0, 3)
					.map((entry) => `L${entry.line}: ${entry.message}`)
					.join(' · ');
			}
			await loadTasks();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.importTasks');
		} finally {
			isImporting = false;
		}
	}

	async function onWorkspaceChange(event: Event) {
		const value = (event.currentTarget as HTMLSelectElement).value;
		selectedWorkspaceId = value;
		authState.setWorkspace(value || null);
		errorMessage = '';
		isLoading = true;
		try {
			await loadTasks();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.loadTasks');
		} finally {
			isLoading = false;
		}
	}

	async function onAssigneeFilterChange(event: Event) {
		selectedAssigneeFilter = (event.currentTarget as HTMLSelectElement).value;
		errorMessage = '';
		isLoading = true;
		try {
			await loadTasks();
		} catch (error_) {
			errorMessage = apiErrorMessage(error_, 'error.loadTasks');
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

<svelte:head><title>Tarefas · Flora</title></svelte:head>

<div class="flex min-h-full min-w-0 flex-col gap-4 p-4 sm:p-6">
	<div class="flex flex-wrap items-start justify-between gap-3">
		<div class="min-w-0">
			<h1 class="text-2xl font-bold tracking-tight">{t['tasks.title']}</h1>
			<p class="text-sm text-muted-foreground">
				{t['tasks.description']}
			</p>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			<Button variant="outline" onclick={exportTasks} disabled={isLoading || !selectedWorkspaceId}>
				{t['tasks.export']}
			</Button>
			<Button
				variant="outline"
				onclick={exportWorkspace}
				disabled={isLoading || !selectedWorkspaceId}
			>
				{t['tasks.exportWorkspace']}
			</Button>
			{#if canWriteTasks}
				<Label for="task-import-assignee" class="text-xs">{t['tasks.importAssignee']}</Label>
				<select
					id="task-import-assignee"
					class="h-8 rounded-md border border-input bg-background px-2 text-xs text-foreground"
					bind:value={importAssigneeId}
					disabled={isImporting || !selectedWorkspaceId}
				>
					<option value="">{t['tasks.importAssigneeNone']}</option>
					{#each assigneeOptions as option (option.id)}
						<option value={option.id}>{option.label}</option>
					{/each}
				</select>
				<Button
					variant="outline"
					onclick={() => importInput?.click()}
					disabled={isImporting || !selectedWorkspaceId}
				>
					{t['tasks.import']}
				</Button>
				<Button
					variant="outline"
					onclick={() => importJsonInput?.click()}
					disabled={isImporting || !selectedWorkspaceId}
				>
					{t['tasks.importJson']}
				</Button>
			{/if}
			<input
				bind:this={importInput}
				type="file"
				accept=".csv,text/csv"
				class="sr-only"
				aria-label={t['tasks.import']}
				onchange={importTasks}
			/>
			<input
				bind:this={importJsonInput}
				type="file"
				accept=".json,application/json"
				class="sr-only"
				aria-label={t['tasks.importJson']}
				onchange={importTasksJson}
			/>
			<Button variant="outline" onclick={refresh} disabled={isLoading}>{t['tasks.refresh']}</Button>
		</div>
	</div>

	{#if errorMessage}
		<div
			role="alert"
			class="rounded-md border border-destructive/30 bg-destructive/5 p-3 text-sm text-destructive"
		>
			{errorMessage}
		</div>
	{/if}
	{#if successMessage}
		<div
			role="status"
			class="rounded-md border border-green-500/30 bg-green-500/5 p-3 text-sm text-green-700 dark:text-green-400"
		>
			{successMessage}
		</div>
	{/if}

	<div class="flex min-w-0 flex-col gap-4">
		{#if canWriteTasks}
			<div data-testid="task-create-panel" class="rounded-lg border p-4">
				<h2 class="mb-3 font-semibold">{t['tasks.createPanelTitle']}</h2>
				<div
					class="grid gap-3 md:grid-cols-2 xl:grid-cols-[minmax(160px,0.9fr)_minmax(180px,1.1fr)_minmax(180px,1.1fr)_auto] xl:items-end"
				>
					<div class="min-w-0 space-y-1">
						<Label for="workspace">{t['tasks.workspace']}</Label>
						<select
							id="workspace"
							class="flex h-9 w-full rounded-md border border-input bg-background px-3 py-1 text-sm text-foreground shadow-sm"
							value={selectedWorkspaceId}
							onchange={onWorkspaceChange}
							disabled={isLoading || workspaces.length === 0}
						>
							{#if workspaces.length === 0}
								<option value="">{t['tasks.noWorkspaces']}</option>
							{:else}
								{#each workspaces as workspace (workspace.id)}
									<option value={workspace.id}>{workspace.name}</option>
								{/each}
							{/if}
						</select>
					</div>
					<div class="min-w-0 space-y-1">
						<Label for="title">{t['tasks.titleLabel']}</Label>
						<Input id="title" bind:value={title} placeholder={t['tasks.titlePlaceholder']} />
					</div>
					<div class="min-w-0 space-y-1">
						<Label for="desc">{t['tasks.descriptionLabel']}</Label>
						<Input
							id="desc"
							bind:value={description}
							placeholder={t['tasks.descriptionPlaceholder']}
						/>
					</div>
					<div
						class="flex flex-wrap items-center gap-3 md:col-span-2 xl:col-span-1 xl:justify-end xl:pb-0.5"
					>
						<label class="flex items-center gap-2 text-sm">
							<input type="checkbox" bind:checked={shouldAssignToMe} />
							{t['tasks.assignToMe']}
						</label>
						{#if canWriteTasks}
							<Button
								class="shrink-0"
								disabled={isSubmitting || !title.trim() || !selectedWorkspaceId}
								onclick={createTask}
							>
								{t['tasks.create']}
							</Button>
						{/if}
					</div>
				</div>
			</div>
		{/if}

		<div data-testid="task-board-panel" class="flex min-w-0 flex-col gap-3 rounded-lg border p-4">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<h2 id="task-list-title" tabindex="-1" class="font-semibold">{t['tasks.listTitle']}</h2>
				<div class="flex min-w-0 flex-wrap items-center gap-2">
					<Label for="task-assignee-filter" class="text-xs">{t['tasks.filterAssignee']}</Label>
					<select
						id="task-assignee-filter"
						class="h-8 rounded-md border border-input bg-background px-2 text-xs text-foreground"
						value={selectedAssigneeFilter}
						onchange={onAssigneeFilterChange}
						disabled={isLoading}
					>
						<option value="">{t['tasks.filterAll']}</option>
						{#each assigneeOptions as option (option.id)}
							<option value={option.id}>{option.label}</option>
						{/each}
					</select>
				</div>
			</div>
			{#if isLoading}
				<p class="text-sm text-muted-foreground">{t['tasks.loading']}</p>
			{:else if tasks.length === 0}
				<p class="text-sm text-muted-foreground">{t['tasks.empty']}</p>
			{:else}
				<KanbanBoard
					{tasks}
					{assigneeOptions}
					busy={isMutating}
					onStatusChange={canWriteTasks ? changeStatus : undefined}
					onAssigneeChange={canAssignTasks ? changeAssignee : undefined}
					onDeleteTask={canDeleteTasks ? deleteTask : undefined}
				/>
			{/if}
		</div>
	</div>
</div>
