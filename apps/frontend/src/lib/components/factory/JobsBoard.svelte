<script lang="ts">
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { format, t } from '$lib/i18n';
	import type { FactoryJobItem } from '$lib/types/factoryJobs';
	import {
		FACTORY_QUEUE_META,
		formatFactoryAge,
		formatFactoryTimestamp,
		isItemStale,
		isItemUnknown,
		safeExternalHref
	} from '$lib/utils/factoryJobs';
	import ApprovalChecklist from './ApprovalChecklist.svelte';
	import MediaPreview from './MediaPreview.svelte';

	let {
		items,
		generatedAt,
		selectedId = null,
		onSelect
	}: {
		items: FactoryJobItem[];
		generatedAt: string;
		selectedId?: string | null;
		onSelect?: (id: string) => void;
	} = $props();

	const columns = $derived(
		FACTORY_QUEUE_META.map((meta) => ({
			...meta,
			items: items.filter((item) => item.queue === meta.queue)
		}))
	);

	function prHref(item: FactoryJobItem): string | null {
		return safeExternalHref(item.links.pr);
	}
</script>

<div class="grid gap-4 lg:grid-cols-4" data-testid="factory-board">
	{#each columns as column (column.queue)}
		<section
			aria-labelledby={`factory-column-${column.queue}`}
			class="flex min-w-0 flex-col gap-3 rounded-lg border border-border bg-muted/20 p-3"
		>
			<div class="space-y-1">
				<h2
					id={`factory-column-${column.queue}`}
					class="flex flex-wrap items-center gap-2 text-sm font-semibold"
				>
					{t[column.labelKey]}
					<Badge variant="outline">
						{format('factory.wipCount', { count: column.items.length })}
					</Badge>
				</h2>
				<p class="text-xs text-muted-foreground">{t[column.hintKey]}</p>
			</div>
			{#if column.items.length === 0}
				<p class="text-xs text-muted-foreground">{t['factory.columnEmpty']}</p>
			{:else}
				<ul class="space-y-2">
					{#each column.items as item (item.id)}
						<li
							class="space-y-2 rounded-lg border border-border bg-background p-3 {selectedId ===
							item.id
								? 'ring-2 ring-ring'
								: ''}"
							data-selected={selectedId === item.id}
						>
							<div class="flex flex-wrap items-center gap-1.5">
								<Button
									variant="link"
									size="xs"
									class="h-auto p-0 font-medium"
									aria-pressed={selectedId === item.id}
									onclick={() => onSelect?.(item.id)}
								>
									{item.id}
								</Button>
								{#if isItemUnknown(item)}
									<Badge variant="outline">{t['factory.tagUnknown']}</Badge>
								{/if}
								{#if isItemStale(item)}
									<Badge variant="destructive">{t['factory.tagStale']}</Badge>
								{/if}
							</div>
							<p class="text-xs">{item.state}</p>
							<p class="text-xs text-muted-foreground">
								{formatFactoryTimestamp(item.state_at)} ·
								{formatFactoryAge(item.state_at, generatedAt)}
							</p>
							<p class="text-xs text-muted-foreground">
								{item.owner ?? t['factory.ownerUnknown']} · {item.state_source}
							</p>
							{#if prHref(item)}
								<a
									href={prHref(item)}
									target="_blank"
									rel="noreferrer"
									class="inline-flex min-h-6 items-center text-xs underline underline-offset-2"
								>
									{t['factory.linkPr']}
								</a>
							{/if}
							{#if item.queue === 'awaiting_approval' || item.checklist.length > 0}
								<ApprovalChecklist checklist={item.checklist} />
							{/if}
							<MediaPreview media={item.media} itemId={item.id} />
						</li>
					{/each}
				</ul>
			{/if}
		</section>
	{/each}
</div>
