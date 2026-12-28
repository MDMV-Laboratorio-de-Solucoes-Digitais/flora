<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ApiError } from '$lib/api/client';
	import { fetchFactoryJobs } from '$lib/api/factoryJobs';
	import { Button } from '$lib/components/ui/button';
	import JobsBoard from '$lib/components/factory/JobsBoard.svelte';
	import JobsFilters from '$lib/components/factory/JobsFilters.svelte';
	import JobsTable from '$lib/components/factory/JobsTable.svelte';
	import { format, t } from '$lib/i18n';
	import { authState } from '$lib/state/AuthState.svelte';
	import {
		FactoryJobsParseError,
		type FactoryJobsResponse,
		type FactoryQueue
	} from '$lib/types/factoryJobs';
	import {
		FACTORY_QUEUE_META,
		factoryStates,
		filterFactoryItems,
		formatFactoryTimestamp,
		orderFactoryItems,
		paginateFactoryItems,
		parseFactoryView,
		serializeFactoryView,
		type FactoryViewMode,
		type FactoryViewPreference
	} from '$lib/utils/factoryJobs';

	let data = $state<FactoryJobsResponse | null>(null);
	let errorMessage = $state('');
	let isLoading = $state(false);
	let loadSequence = 0;
	let lastLoadKey = '';

	const viewState = $derived(parseFactoryView(page.url.searchParams));
	const states = $derived(data ? factoryStates(data.items) : []);
	const filteredItems = $derived(
		data
			? filterFactoryItems(data.items, {
					queue: viewState.queue,
					state: viewState.state,
					query: viewState.query
				})
			: []
	);
	const orderedItems = $derived(orderFactoryItems(filteredItems));
	const paged = $derived(paginateFactoryItems(orderedItems, viewState.page));
	const selectedItem = $derived(
		data?.items.find((item) => item.id === viewState.selectedId) ?? null
	);

	function messageForError(error: unknown): string {
		if (error instanceof ApiError) {
			if (error.status === 401) return t['factory.errorUnauthorized'];
			if (error.status === 403) return t['factory.errorForbidden'];
			if (error.status === 504) return t['factory.errorTimeout'];
			if (error.status === 502) return t['factory.errorInvalidResponse'];
			return t['factory.errorUnavailable'];
		}
		return error instanceof FactoryJobsParseError ? t['factory.errorInvalidResponse'] : t['factory.errorUnavailable'];
	}

	async function load() {
		const sequence = ++loadSequence;
		isLoading = true;
		errorMessage = '';
		try {
			const result = await fetchFactoryJobs();
			if (sequence !== loadSequence) return;
			data = result;
		} catch (error) {
			if (sequence !== loadSequence) return;
			errorMessage = messageForError(error);
		} finally {
			if (sequence === loadSequence) isLoading = false;
		}
	}

	function updateView(patch: Partial<FactoryViewPreference>) {
		const next = { ...viewState, ...patch };
		if (patch.queue !== undefined || patch.state !== undefined || patch.query !== undefined) {
			next.page = 1;
		}
		const queryString = serializeFactoryView(next);
		void goto(`/factory${queryString ? `?${queryString}` : ''}`, {
			replaceState: true,
			keepFocus: true
		});
	}

	$effect(() => {
		const token = authState.token;
		const organizationId = authState.organizationId;
		if (!token || !organizationId) return;
		const key = `${token}|${organizationId}`;
		if (key === lastLoadKey) return;
		lastLoadKey = key;
		void load();
	});
</script>

<svelte:head>
	<title>{t['factory.title']} · {t['app.name']}</title>
</svelte:head>

<div class="mx-auto max-w-7xl space-y-5 p-4 md:p-6" aria-busy={isLoading}>
	<header class="flex flex-wrap items-start justify-between gap-3">
		<div class="space-y-1">
			<h1 class="text-2xl font-semibold tracking-tight">{t['factory.title']}</h1>
			<p class="text-sm text-muted-foreground">{t['factory.description']}</p>
		</div>
		<Button variant="outline" disabled={isLoading} onclick={() => void load()}>
			{isLoading ? t['factory.loadingShort'] : t['factory.refresh']}
		</Button>
	</header>

	{#if isLoading && !data}
		<p role="status" class="text-sm text-muted-foreground">{t['factory.loading']}</p>
	{/if}

	{#if errorMessage}
		<div
			role="alert"
			class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-destructive/40 bg-destructive/10 p-3 text-sm"
		>
			<p>{errorMessage}</p>
			<Button variant="outline" size="sm" onclick={() => void load()}>
				{t['factory.retry']}
			</Button>
		</div>
	{/if}

	{#if data}
		<p class="text-xs text-muted-foreground">
			{format('factory.generatedAt', { date: formatFactoryTimestamp(data.generated_at) })}
		</p>

		{#if data.errors.length > 0}
			<section
				aria-labelledby="factory-partial-errors"
				class="space-y-1 rounded-lg border border-border p-3 text-xs"
			>
				<h2 id="factory-partial-errors" class="font-medium">{t['factory.partialErrors']}</h2>
				<ul class="list-disc pl-5">
					{#each data.errors as error, index (error.queue + error.at + index)}
						<li>{format('factory.errorItem', { queue: error.queue, message: error.message })}</li>
					{/each}
				</ul>
			</section>
		{/if}

		<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
			{#each FACTORY_QUEUE_META as meta (meta.queue)}
				<div class="rounded-lg border border-border p-3">
					<p class="text-xs text-muted-foreground">{t[meta.labelKey]}</p>
					<p class="text-2xl font-semibold">{data.queues[meta.queue]}</p>
					<p class="text-xs text-muted-foreground">{t[meta.hintKey]}</p>
				</div>
			{/each}
		</div>

		<JobsFilters
			view={viewState.view}
			queue={viewState.queue}
			stateFilter={viewState.state}
			query={viewState.query}
			{states}
			{isLoading}
			onViewChange={(view: FactoryViewMode) => updateView({ view })}
			onQueueChange={(queue: 'all' | FactoryQueue) => updateView({ queue })}
			onStateChange={(state) => updateView({ state })}
			onQueryChange={(query) => updateView({ query })}
			onRefresh={() => void load()}
		/>

		{#if data.items.length === 0}
			<p class="rounded-lg border border-border p-4 text-sm text-muted-foreground">
				{t['factory.empty']}
			</p>
		{:else if orderedItems.length === 0}
			<p class="rounded-lg border border-border p-4 text-sm text-muted-foreground">
				{t['factory.emptyFilter']}
			</p>
		{:else if viewState.view === 'board'}
			<JobsBoard
				items={orderedItems}
				generatedAt={data.generated_at}
				selectedId={viewState.selectedId}
				onSelect={(id) => updateView({ selectedId: id })}
			/>
		{:else}
			<JobsTable
				items={paged.items}
				generatedAt={data.generated_at}
				selectedId={viewState.selectedId}
				onSelect={(id) => updateView({ selectedId: id })}
			/>
			{#if paged.pageCount > 1}
				<nav aria-label={t['factory.pagination']} class="flex items-center justify-between gap-2">
					<Button
						variant="outline"
						size="sm"
						disabled={paged.page <= 1}
						onclick={() => updateView({ page: paged.page - 1 })}
					>
						{t['factory.previousPage']}
					</Button>
					<p class="text-xs text-muted-foreground">
						{format('factory.pageInfo', { page: paged.page, total: paged.pageCount })}
					</p>
					<Button
						variant="outline"
						size="sm"
						disabled={paged.page >= paged.pageCount}
						onclick={() => updateView({ page: paged.page + 1 })}
					>
						{t['factory.nextPage']}
					</Button>
				</nav>
			{/if}
		{/if}

		{#if selectedItem}
			<section
				aria-labelledby="factory-selected-title"
				class="space-y-1 rounded-lg border border-border p-3 text-sm"
			>
				<h2 id="factory-selected-title" class="font-medium">{t['factory.selectedTitle']}</h2>
				<p>
					{selectedItem.id} · {selectedItem.state} · {formatFactoryTimestamp(selectedItem.state_at)}
				</p>
			</section>
		{/if}
	{/if}
</div>
