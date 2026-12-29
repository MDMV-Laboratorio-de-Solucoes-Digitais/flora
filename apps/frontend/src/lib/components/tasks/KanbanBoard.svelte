<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Card, CardContent, CardHeader, CardTitle } from '$lib/components/ui/card';
	import { tick } from 'svelte';
	import { BOARD_COLUMNS, groupByStatus, isValidMove } from './kanban.svelte';
	import { resolveAssigneeLabel, resolveSelectOutcome } from './status-patch.svelte';
	import type { BoardAssigneeOption, BoardTask } from './types';
	import { format, t } from '$lib/i18n';

	/**
	 * Collaborative Kanban board. Controlled component: the parent owns the task
	 * list and persists status, assignee, and delete actions via the API.
	 * Provides both drag-and-drop and accessible keyboard/select transitions (WCAG 2.2 SC 2.5.7).
	 */
	let {
		tasks,
		assigneeOptions = [],
		onStatusChange,
		onAssigneeChange,
		onDeleteTask,
		busy = false
	}: {
		tasks: BoardTask[];
		assigneeOptions?: readonly BoardAssigneeOption[];
		onStatusChange?: ((id: string, status: string) => Promise<void>) | undefined;
		onAssigneeChange?: ((id: string, assigneeId: string | null) => Promise<void>) | undefined;
		onDeleteTask?: ((task: BoardTask) => Promise<void>) | undefined;
		busy?: boolean;
	} = $props();

	const grouped = $derived(groupByStatus(tasks));

	let draggedId = $state<string | null>(null);
	let draggedFromStatus = $state<string | null>(null);
	let confirmingDeleteId = $state<string | null>(null);

	function handleDragStart(event: DragEvent, task: BoardTask, fromStatus: string) {
		draggedId = task.id;
		draggedFromStatus = fromStatus;
		if (!event.dataTransfer) {
			return;
		}

		event.dataTransfer.effectAllowed = 'move';
		event.dataTransfer.setData('text/plain', task.id);
	}

	function handleDragOver(event: DragEvent) {
		event.preventDefault();
		if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
	}

	function handleDrop(event: DragEvent, targetStatus: string) {
		event.preventDefault();
		const id = draggedId;
		const from = draggedFromStatus;
		draggedId = null;
		draggedFromStatus = null;
		if (!id || !isValidMove(from, targetStatus)) return;
		void applyStatusDrag(id, targetStatus);
	}

	async function applyStatusDrag(id: string, targetStatus: string) {
		if (!onStatusChange) return;
		try {
			await onStatusChange(id, targetStatus);
		} catch {
			// The parent already surfaced the failure in its error banner.
		}
	}

	async function handleStatusSelect(task: BoardTask, event: Event) {
		if (!onStatusChange) return;
		const select = event.currentTarget as HTMLSelectElement;
		const attempted = select.value;
		if (!attempted || attempted === task.status) {
			select.value = task.status;
			return;
		}
		let isApplied = true;
		try {
			await onStatusChange(task.id, attempted);
		} catch {
			isApplied = false;
		}
		select.value = resolveSelectOutcome(isApplied, task.status, attempted);
	}

	async function handleAssigneeSelect(task: BoardTask, event: Event) {
		if (!onAssigneeChange) return;
		const select = event.currentTarget as HTMLSelectElement;
		const attempted = select.value;
		const persisted = task.assignee_id ?? '';
		if (attempted === persisted) {
			select.value = persisted;
			return;
		}
		let isApplied = true;
		try {
			await onAssigneeChange(task.id, attempted || null);
		} catch {
			isApplied = false;
		}
		select.value = resolveSelectOutcome(isApplied, persisted, attempted);
	}

	function hasOption(id: string | null | undefined): boolean {
		return Boolean(id && assigneeOptions.some((opt) => opt.id === id));
	}
</script>

<div
	id="task-board"
	tabindex="-1"
	aria-busy={busy}
	role="group"
	aria-label={t['tasks.listTitle']}
	class="flex w-full min-w-0 scrollbar-thin gap-4 overflow-x-auto overscroll-x-contain p-2"
>
	{#each grouped as col (col.id)}
		<div
			class="flex min-h-[200px] min-w-[260px] flex-1 basis-0 flex-col rounded-xl bg-muted/40 p-3"
			ondragover={handleDragOver}
			ondrop={(event) => handleDrop(event, col.status)}
			role="region"
			aria-label={`${t['kanban.column']} ${col.title}`}
		>
			<div class="mb-3 flex items-center justify-between px-1">
				<h3 class="min-w-0 font-semibold break-words">{col.title}</h3>
				<span class="rounded-full bg-muted px-2 py-0.5 text-xs font-medium text-muted-foreground">
					{col.items.length}
				</span>
			</div>

			<div class="flex min-h-[150px] flex-1 flex-col gap-2 overflow-y-auto">
				{#each col.items as task (task.id)}
					<div
						role="group"
						aria-label={task.title}
						draggable={Boolean(onStatusChange)}
						ondragstart={(event) => handleDragStart(event, task, col.status)}
						class="cursor-grab rounded-lg transition-all hover:ring-2 hover:ring-primary/50 active:cursor-grabbing"
					>
						<Card class="shadow-sm">
							<CardHeader class="space-y-1 p-3 pb-0">
								<div class="flex items-start justify-between gap-2">
									<CardTitle class="min-w-0 text-sm font-medium break-words">
										{task.title}
									</CardTitle>
									<span
										class="max-w-[55%] shrink-0 truncate rounded bg-secondary px-1.5 py-0.5 text-[11px] font-medium text-secondary-foreground"
										title={resolveAssigneeLabel(
											task,
											assigneeOptions,
											t['tasks.unassigned'],
											t['tasks.unknownAssignee']
										)}
									>
										{resolveAssigneeLabel(
											task,
											assigneeOptions,
											t['tasks.unassigned'],
											t['tasks.unknownAssignee']
										)}
									</span>
								</div>
							</CardHeader>
							<CardContent class="space-y-2 p-3 pt-2">
								{#if task.description}
									<p class="text-xs text-muted-foreground">{task.description}</p>
								{/if}

								<div class="flex flex-col gap-1.5 pt-1">
									{#if onStatusChange}
										<select
											aria-label={format('tasks.statusFor', { title: task.title })}
											class="h-8 w-full rounded-md border border-input bg-background px-2 text-xs text-foreground"
											value={task.status}
											onchange={(event) => handleStatusSelect(task, event)}
										>
											{#each BOARD_COLUMNS as statusCol (statusCol.status)}
												<option value={statusCol.status}>{statusCol.title}</option>
											{/each}
										</select>
									{/if}

									{#if onAssigneeChange}
										<select
											aria-label={format('tasks.assigneeFor', { title: task.title })}
											class="h-8 w-full rounded-md border border-input bg-background px-2 text-xs text-foreground"
											value={task.assignee_id ?? ''}
											onchange={(event) => handleAssigneeSelect(task, event)}
										>
											<option value="">{t['tasks.unassigned']}</option>
											{#if task.assignee_id && !hasOption(task.assignee_id)}
												<option value={task.assignee_id}>
													{resolveAssigneeLabel(
														task,
														assigneeOptions,
														t['tasks.unassigned'],
														t['tasks.unknownAssignee']
													)}
												</option>
											{/if}
											{#each assigneeOptions as option (option.id)}
												<option value={option.id}>{option.label}</option>
											{/each}
										</select>
									{/if}

									{#if onDeleteTask}
										{#if confirmingDeleteId === task.id}
											<div class="flex items-center gap-2">
												<Button
													size="sm"
													variant="destructive"
													class="h-7 px-2 text-xs"
													onclick={async () => {
														confirmingDeleteId = null;
														let isDeleted = true;
														if (onDeleteTask) {
															try {
																await onDeleteTask(task);
															} catch {
																isDeleted = false;
															}
														}
														await tick();
														if (isDeleted) {
															const target =
																document.querySelector<HTMLElement>('#task-board') ??
																document.querySelector<HTMLElement>('#task-list-title');
															target?.focus();
														} else {
															document
																.querySelector<HTMLElement>(`#task-delete-${task.id}`)
																?.focus();
														}
													}}
												>
													{t['tasks.deleteConfirm']}
												</Button>
												<Button
													size="sm"
													variant="outline"
													class="h-7 px-2 text-xs"
													onclick={async () => {
														confirmingDeleteId = null;
														await tick();
														document.querySelector<HTMLElement>(`#task-delete-${task.id}`)?.focus();
													}}
												>
													{t['tasks.deleteCancel']}
												</Button>
											</div>
										{:else}
											<Button
												id={`task-delete-${task.id}`}
												size="sm"
												variant="outline"
												class="h-7 self-start px-2 text-xs"
												aria-label={format('tasks.deleteFor', { title: task.title })}
												onclick={() => (confirmingDeleteId = task.id)}
											>
												{t['tasks.delete']}
											</Button>
										{/if}
									{/if}
								</div>
							</CardContent>
						</Card>
					</div>
				{/each}
			</div>
		</div>
	{/each}
</div>
