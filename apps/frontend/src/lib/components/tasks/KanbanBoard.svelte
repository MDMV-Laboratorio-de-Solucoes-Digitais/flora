<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Card, CardContent, CardHeader, CardTitle } from '$lib/components/ui/card';
	import { BOARD_COLUMNS, groupByStatus, isValidMove } from './kanban.svelte';
	import { resolveAssigneeLabel } from './status-patch.svelte';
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
		onDeleteTask
	}: {
		tasks: BoardTask[];
		assigneeOptions?: readonly BoardAssigneeOption[];
		onStatusChange: (id: string, status: string) => void;
		onAssigneeChange?: ((id: string, assigneeId: string | null) => void) | undefined;
		onDeleteTask?: ((task: BoardTask) => void) | undefined;
	} = $props();

	const grouped = $derived(groupByStatus(tasks));

	let draggedId = $state<string | null>(null);
	let draggedFromStatus = $state<string | null>(null);
	let confirmingDeleteId = $state<string | null>(null);

	function handleDragStart(event: DragEvent, task: BoardTask, fromStatus: string) {
		draggedId = task.id;
		draggedFromStatus = fromStatus;
		if (event.dataTransfer) {
			event.dataTransfer.effectAllowed = 'move';
			event.dataTransfer.setData('text/plain', task.id);
		}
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
		onStatusChange(id, targetStatus);
	}

	function handleStatusSelect(task: BoardTask, event: Event) {
		const nextStatus = (event.currentTarget as HTMLSelectElement).value;
		if (nextStatus && nextStatus !== task.status) {
			onStatusChange(task.id, nextStatus);
		}
	}

	function handleAssigneeSelect(task: BoardTask, event: Event) {
		if (!onAssigneeChange) return;
		const value = (event.currentTarget as HTMLSelectElement).value;
		onAssigneeChange(task.id, value || null);
	}

	function hasOption(id: string | null | undefined): boolean {
		return Boolean(id && assigneeOptions.some((opt) => opt.id === id));
	}
</script>

<div class="flex h-full w-full scrollbar-thin gap-4 overflow-x-auto p-2">
	{#each grouped as col (col.id)}
		<div
			class="flex h-full min-h-[200px] w-80 shrink-0 flex-col rounded-xl bg-muted/40 p-3"
			ondragover={handleDragOver}
			ondrop={(event) => handleDrop(event, col.status)}
			role="region"
			aria-label={`${t['kanban.column']} ${col.title}`}
		>
			<div class="mb-3 flex items-center justify-between px-1">
				<h3 class="font-semibold">{col.title}</h3>
				<span class="rounded-full bg-muted px-2 py-0.5 text-xs font-medium text-muted-foreground"
					>{col.items.length}</span
				>
			</div>

			<div class="flex min-h-[150px] flex-1 flex-col gap-2 overflow-y-auto">
				{#each col.items as task (task.id)}
					<div
						role="group"
						aria-label={task.title}
						draggable="true"
						ondragstart={(event) => handleDragStart(event, task, col.status)}
						class="cursor-grab rounded-lg transition-all hover:ring-2 hover:ring-primary/50 active:cursor-grabbing"
					>
						<Card class="shadow-sm">
							<CardHeader class="space-y-1 p-3 pb-0">
								<div class="flex items-start justify-between gap-2">
									<CardTitle class="text-sm font-medium">{task.title}</CardTitle>
									<span
										class="shrink-0 rounded bg-secondary px-1.5 py-0.5 text-[11px] font-medium text-secondary-foreground"
									>
										{resolveAssigneeLabel(task, assigneeOptions, t['tasks.unassigned'])}
									</span>
								</div>
							</CardHeader>
							<CardContent class="space-y-2 p-3 pt-2">
								{#if task.description}
									<p class="text-xs text-muted-foreground">{task.description}</p>
								{/if}

								<div class="flex flex-col gap-1.5 pt-1">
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
													{resolveAssigneeLabel(task, assigneeOptions, t['tasks.unassigned'])}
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
													onclick={() => {
														confirmingDeleteId = null;
														onDeleteTask?.(task);
													}}
												>
													{t['tasks.deleteConfirm']}
												</Button>
												<Button
													size="sm"
													variant="outline"
													class="h-7 px-2 text-xs"
													onclick={() => (confirmingDeleteId = null)}
												>
													{t['tasks.deleteCancel']}
												</Button>
											</div>
										{:else}
											<Button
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
