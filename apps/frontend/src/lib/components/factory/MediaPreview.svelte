<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { format, t } from '$lib/i18n';
	import type { FactoryMediaAsset } from '$lib/types/factoryJobs';

	let { media = [], itemId }: { media?: FactoryMediaAsset[]; itemId: string } = $props();

	let openIndex = $state<number | null>(null);
	let lastTrigger = $state<HTMLButtonElement | null>(null);

	const openAsset = $derived(openIndex === null ? null : (media[openIndex] ?? null));
	const dialogId = $derived(`factory-media-dialog-${itemId}`);

	function openPreview(index: number, trigger: HTMLButtonElement | null = null) {
		openIndex = index;
		if (trigger) lastTrigger = trigger;
	}

	function closePreview() {
		openIndex = null;
		lastTrigger?.focus();
	}

	function handleKeydown(event: KeyboardEvent) {
		if (openIndex === null || event.key !== 'Escape') {
			return;
		}

		event.preventDefault();
		closePreview();
	}

	function triggerFromEvent(event: Event): HTMLButtonElement | null {
		const target = event.currentTarget;
		return target instanceof HTMLButtonElement ? target : null;
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if media.length > 0}
	<div class="space-y-2">
		<div class="flex flex-wrap gap-1.5">
			{#each media as asset, index (`${index}-${asset.url}`)}
				<Button
					variant="outline"
					size="xs"
					aria-label={format('factory.mediaPreviewFor', { caption: asset.caption })}
					aria-expanded={openIndex === index}
					aria-controls={dialogId}
					onmouseenter={() => openPreview(index)}
					onfocus={(event) => openPreview(index, triggerFromEvent(event))}
					onclick={(event) => openPreview(index, triggerFromEvent(event))}
				>
					{t['factory.mediaPreview']}
				</Button>
			{/each}
		</div>
		{#if openAsset}
			<div
				id={dialogId}
				role="dialog"
				aria-modal="false"
				aria-label={t['factory.mediaPreviewTitle']}
				tabindex="-1"
				class="rounded-lg border border-border bg-background p-3 shadow-sm"
			>
				<div class="mb-2 flex items-center justify-between gap-2">
					<p class="text-xs font-medium">{t['factory.mediaPreviewTitle']}</p>
					<Button variant="ghost" size="xs" onclick={closePreview}>{t['factory.close']}</Button>
				</div>
				<figure class="space-y-1">
					<img
						src={openAsset.url}
						alt={openAsset.alt}
						class="max-h-64 max-w-full rounded-md border border-border object-contain"
					/>
					<figcaption class="text-xs text-muted-foreground">{openAsset.caption}</figcaption>
				</figure>
			</div>
		{/if}
	</div>
{/if}
