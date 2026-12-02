<script lang="ts">
	import { cn } from '$lib/utils.js';

	type Properties = {
		class?: string;
		size?: number;
		withWordmark?: boolean;
	};

	let { class: className, size = 28, withWordmark = true }: Properties = $props();
</script>

<span class={cn('inline-flex items-center gap-2.5 text-ink', className)}>
	<svg
		width={size}
		height={size}
		viewBox="0 0 32 32"
		fill="none"
		aria-hidden="true"
		focusable="false"
		class="shrink-0"
	>
		<!-- Seed + stem + two leaves: a geometric sprout that reads at 24px. -->
		<circle cx="16" cy="25.5" r="2.5" fill="currentColor" opacity="0.9" />
		<path d="M16 24V14" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
		<path
			d="M16 17.5c0-4.2 3.4-7.6 7.6-7.6 0 4.2-3.4 7.6-7.6 7.6Z"
			fill="currentColor"
			opacity="0.92"
		/>
		<path
			d="M16 21c0-3.6-2.9-6.5-6.5-6.5 0 3.6 2.9 6.5 6.5 6.5Z"
			fill="currentColor"
			opacity="0.55"
		/>
	</svg>
	{#if withWordmark}
		<span class="font-display text-[1.35rem] leading-none font-semibold tracking-[-0.02em]">
			Flora
		</span>
	{/if}
</span>
