<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import { cn } from '$lib/utils.js';

	type Properties = {
		class?: string;
		delay?: number;
		children: Snippet;
	};

	let { class: className, delay = 0, children }: Properties = $props();

	let element = $state<HTMLDivElement | null>(null);
	// Content is visible by default so SSR, no-JS and above-the-fold readers never
	// get a blank section; only off-screen elements are animated in.
	let isVisible = $state(true);
	let isAnimating = $state(false);

	onMount(() => {
		if (!element) return;
		const isReducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;
		if (isReducedMotion) return;
		if (element.getBoundingClientRect().top <= innerHeight * 0.92) return;

		isVisible = false;
		isAnimating = true;
		const observer = new IntersectionObserver(
			(entries) => {
				if (entries.every((entry) => !entry.isIntersecting)) return;
				isVisible = true;
				observer.disconnect();
			},
			{ threshold: 0.12, rootMargin: '0px 0px -6% 0px' }
		);
		observer.observe(element);
		return () => observer.disconnect();
	});
</script>

<div
	bind:this={element}
	class={cn(
		isAnimating && 'transition-[opacity,transform] duration-700 ease-out',
		isVisible ? 'translate-y-0 opacity-100' : 'translate-y-4 opacity-0',
		'print:translate-y-0 print:opacity-100',
		className
	)}
	style:transition-delay={isAnimating && isVisible ? `${delay}ms` : undefined}
>
	{@render children()}
</div>
