<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { t } from '$lib/i18n';
	import type { FactoryQueue } from '$lib/types/factoryJobs';
	import { FACTORY_QUEUE_META, type FactoryViewMode } from '$lib/utils/factoryJobs';

	let {
		view,
		queue,
		stateFilter,
		query,
		states,
		isLoading,
		onViewChange,
		onQueueChange,
		onStateChange,
		onQueryChange,
		onRefresh
	}: {
		view: FactoryViewMode;
		queue: 'all' | FactoryQueue;
		stateFilter: string;
		query: string;
		states: string[];
		isLoading: boolean;
		onViewChange: (view: FactoryViewMode) => void;
		onQueueChange: (queue: 'all' | FactoryQueue) => void;
		onStateChange: (state: string) => void;
		onQueryChange: (query: string) => void;
		onRefresh: () => void;
	} = $props();
</script>

<div
	class="flex flex-wrap items-end gap-3 rounded-lg border border-border p-3"
	role="group"
	aria-label={t['factory.filterTitle']}
>
	<div class="min-w-48 flex-1 space-y-1">
		<Label for="factory-query">{t['factory.filterQuery']}</Label>
		<Input
			id="factory-query"
			type="search"
			value={query}
			placeholder={t['factory.filterQueryPlaceholder']}
			oninput={(event) => onQueryChange(event.currentTarget.value)}
		/>
	</div>
	<div class="space-y-1">
		<Label for="factory-queue">{t['factory.filterQueue']}</Label>
		<select
			id="factory-queue"
			class="h-8 rounded-lg border border-input bg-background px-2.5 text-sm outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
			value={queue}
			onchange={(event) => onQueueChange(event.currentTarget.value as 'all' | FactoryQueue)}
		>
			<option value="all">{t['factory.filterAllQueues']}</option>
			{#each FACTORY_QUEUE_META as meta (meta.queue)}
				<option value={meta.queue}>{t[meta.labelKey]}</option>
			{/each}
		</select>
	</div>
	<div class="space-y-1">
		<Label for="factory-state">{t['factory.filterState']}</Label>
		<select
			id="factory-state"
			class="h-8 rounded-lg border border-input bg-background px-2.5 text-sm outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
			value={stateFilter}
			onchange={(event) => onStateChange(event.currentTarget.value)}
		>
			<option value="">{t['factory.filterAllStates']}</option>
			{#each states as state (state)}
				<option value={state}>{state}</option>
			{/each}
		</select>
	</div>
	<div class="space-y-1">
		<span class="block text-xs font-medium">{t['factory.filterView']}</span>
		<div class="flex gap-1" role="group" aria-label={t['factory.filterView']}>
			<Button
				size="sm"
				variant={view === 'table' ? 'default' : 'outline'}
				aria-pressed={view === 'table'}
				onclick={() => onViewChange('table')}
			>
				{t['factory.viewTable']}
			</Button>
			<Button
				size="sm"
				variant={view === 'board' ? 'default' : 'outline'}
				aria-pressed={view === 'board'}
				onclick={() => onViewChange('board')}
			>
				{t['factory.viewBoard']}
			</Button>
		</div>
	</div>
	<Button variant="outline" size="sm" disabled={isLoading} onclick={onRefresh}>
		{t['factory.refresh']}
	</Button>
</div>
