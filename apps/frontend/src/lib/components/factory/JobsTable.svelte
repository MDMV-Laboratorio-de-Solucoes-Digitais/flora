<script lang="ts">
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { t } from '$lib/i18n';
	import type { FactoryJobItem } from '$lib/types/factoryJobs';
	import {
		FACTORY_QUEUE_LABELS,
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

	function linkTargets(item: FactoryJobItem): Array<{ href: string; label: string }> {
		const targets: Array<{ href: string; label: string }> = [];
		const pr = safeExternalHref(item.links.pr);
		const validation = safeExternalHref(item.links.validation);
		if (pr) targets.push({ href: pr, label: t['factory.linkPr'] });
		if (validation) targets.push({ href: validation, label: t['factory.linkValidation'] });
		return targets;
	}
</script>

{#if items.length === 0}
	<p class="rounded-lg border border-border p-4 text-sm text-muted-foreground">
		{t['factory.emptyFilter']}
	</p>
{:else}
	<div class="overflow-x-auto rounded-lg border border-border">
		<table class="w-full text-left text-sm">
			<caption class="sr-only">{t['factory.tableCaption']}</caption>
			<thead class="border-b border-border bg-muted/40 text-xs uppercase">
				<tr>
					<th scope="col" class="px-3 py-2">{t['factory.columnItem']}</th>
					<th scope="col" class="px-3 py-2">{t['factory.columnQueue']}</th>
					<th scope="col" class="px-3 py-2">{t['factory.columnSource']}</th>
					<th scope="col" class="px-3 py-2">{t['factory.columnUpdated']}</th>
					<th scope="col" class="px-3 py-2">{t['factory.columnOwner']}</th>
					<th scope="col" class="px-3 py-2">{t['factory.columnLinks']}</th>
					<th scope="col" class="px-3 py-2">{t['factory.columnChecklist']}</th>
				</tr>
			</thead>
			<tbody>
				{#each items as item (item.id)}
					<tr
						class="border-b border-border/60 align-top last:border-b-0 {selectedId === item.id
							? 'bg-muted/50'
							: ''}"
						data-selected={selectedId === item.id}
					>
						<td class="px-3 py-2">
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
							<p class="text-xs text-muted-foreground">{item.state}</p>
						</td>
						<td class="px-3 py-2">{t[FACTORY_QUEUE_LABELS[item.queue]]}</td>
						<td class="px-3 py-2 text-xs">{item.state_source}</td>
						<td class="px-3 py-2 text-xs">
							<time datetime={item.state_at ?? undefined}>
								{formatFactoryTimestamp(item.state_at)}
							</time>
							<p class="text-muted-foreground">
								{formatFactoryAge(item.state_at, generatedAt)}
							</p>
						</td>
						<td class="px-3 py-2 text-xs">{item.owner ?? t['factory.ownerUnknown']}</td>
						<td class="px-3 py-2 text-xs">
							<div class="flex flex-col items-start gap-1">
								{#each linkTargets(item) as link (link.label)}
									<a
										href={link.href}
										target="_blank"
										rel="noreferrer"
										class="inline-flex min-h-6 items-center underline underline-offset-2"
									>
										{link.label}
									</a>
								{:else}
									<span class="text-muted-foreground">{t['factory.noLinks']}</span>
								{/each}
							</div>
						</td>
						<td class="px-3 py-2">
							<div class="space-y-2">
								{#if item.queue === 'awaiting_approval' || item.checklist.length > 0}
									<ApprovalChecklist checklist={item.checklist} />
								{/if}
								<MediaPreview media={item.media} itemId={item.id} />
							</div>
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
{/if}
