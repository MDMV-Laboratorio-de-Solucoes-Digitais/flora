<script lang="ts">
	import { Badge } from '$lib/components/ui/badge';
	import { t } from '$lib/i18n';
	import type { ChecklistResult, FactoryChecklistCriterion } from '$lib/types/factoryJobs';
	import {
		CHECKLIST_RESULT_LABELS,
		displayChecklistLabel,
		isChecklistApprovable,
		safeExternalHref
	} from '$lib/utils/factoryJobs';

	let { checklist = [] }: { checklist?: FactoryChecklistCriterion[] } = $props();

	const isApprovable = $derived(isChecklistApprovable(checklist));

	function resultVariant(
		result: ChecklistResult
	): 'default' | 'destructive' | 'outline' | 'secondary' {
		switch (result) {
			case 'pass': {
				return 'default';
			}
			case 'fail': {
				return 'destructive';
			}
			case 'na': {
				return 'secondary';
			}
			default: {
				return 'outline';
			}
		}
	}

	function anchorHref(criterion: FactoryChecklistCriterion): string | undefined {
		return safeExternalHref(criterion.anchor) ?? undefined;
	}
</script>

<div class="space-y-2 rounded-lg border border-border p-2 text-xs" data-testid="factory-checklist">
	<p class="font-medium">
		{isApprovable ? t['factory.checklistApprovable'] : t['factory.checklistNotApprovable']}
	</p>
	{#if checklist.length === 0}
		<p class="text-muted-foreground">{t['factory.checklistMissing']}</p>
	{:else}
		<ul class="space-y-1">
			{#each checklist as criterion (criterion.id)}
				<li class="flex flex-wrap items-center gap-1.5">
					<Badge variant={resultVariant(criterion.result)}>
						{t[CHECKLIST_RESULT_LABELS[criterion.result]]}
					</Badge>
					<span>{displayChecklistLabel(criterion)}</span>
					{#if anchorHref(criterion)}
						<a
							href={anchorHref(criterion)}
							target="_blank"
							rel="noreferrer"
							class="inline-flex min-h-6 items-center underline underline-offset-2"
						>
							{t['factory.checklistAnchor']}
						</a>
					{:else}
						<span class="text-muted-foreground">{t['factory.checklistNoAnchor']}</span>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</div>
