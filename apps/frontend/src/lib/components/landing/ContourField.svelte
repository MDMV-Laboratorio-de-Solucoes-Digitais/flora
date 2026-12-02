<script lang="ts">
	import { cn } from '$lib/utils.js';

	type Properties = {
		class?: string;
		tone?: 'light' | 'dark';
	};

	let { class: className, tone = 'light' }: Properties = $props();

	// Concentric, slightly off-centre ellipses evoke growth rings / topographic
	// contours: the Flora metaphor without literal leaf clip-art.
	const rings = Array.from({ length: 18 }, (_, index) => {
		const step = index + 1;
		return {
			cx: 450 + (index % 3) * 7,
			cy: 450 - (index % 4) * 6,
			rx: 42 + step * 24,
			ry: 38 + step * 22,
			rot: -12 + (index % 5) * 3,
			opacity: Math.max(0.14, 0.62 - index * 0.026),
			width: index % 4 === 0 ? 1.6 : 1
		};
	});
</script>

<svg
	class={cn(
		'pointer-events-none select-none',
		tone === 'dark' ? 'text-flora-bright' : 'text-flora',
		className
	)}
	viewBox="0 0 900 900"
	fill="none"
	aria-hidden="true"
	focusable="false"
>
	{#each rings as ring (ring.rx)}
		<ellipse
			cx={ring.cx}
			cy={ring.cy}
			rx={ring.rx}
			ry={ring.ry}
			transform={`rotate(${ring.rot} ${ring.cx} ${ring.cy})`}
			stroke="currentColor"
			stroke-width={ring.width}
			opacity={ring.opacity}
		/>
	{/each}
</svg>
