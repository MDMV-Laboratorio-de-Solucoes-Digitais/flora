<script lang="ts">
	import { ArrowRight, ArrowUpRight } from '@lucide/svelte';
	import ContourField from './ContourField.svelte';
	import Reveal from './Reveal.svelte';

	const readmeUrl = 'https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora#readme';
</script>

<section
	class="relative isolate overflow-hidden border-t border-paper/10 bg-forest py-24 text-paper sm:py-28 lg:py-32"
>
	<ContourField
		tone="dark"
		class="absolute top-1/2 left-1/2 h-[900px] w-[900px] -translate-x-1/2 -translate-y-1/2 opacity-25 sm:h-[1100px] sm:w-[1100px] sm:opacity-30"
	/>

	<div
		class="pointer-events-none absolute inset-x-0 top-0 h-px bg-linear-to-r from-transparent via-paper/25 to-transparent"
		aria-hidden="true"
	></div>

	<div class="relative mx-auto w-full max-w-[1200px] px-5 sm:px-8">
		<Reveal class="mx-auto flex max-w-[720px] flex-col items-center text-center">
			<p class="font-mono text-[10px] tracking-[0.24em] text-flora-bright uppercase">
				Flora · instância própria
			</p>

			<h2
				class="mt-5 font-display text-[clamp(2.6rem,6.4vw,5rem)] leading-[0.95] font-semibold tracking-[-0.035em] text-balance text-paper"
			>
				Plante sua <em class="text-flora-bright italic">instância</em>.
			</h2>

			<p class="mt-6 max-w-[46ch] text-[15px]/[1.75] text-paper/80 sm:text-base/[1.75]">
				Leva minutos para subir. Leva anos para querer sair.
			</p>

			<div class="mt-9 flex flex-col items-stretch gap-3 sm:flex-row sm:items-center">
				<a
					href="/login"
					class="group inline-flex h-12 items-center justify-center gap-2 rounded-[4px] bg-paper px-7 text-sm font-semibold text-forest transition-colors duration-200 hover:bg-sprout-soft focus-visible:ring-2 focus-visible:ring-flora-bright focus-visible:ring-offset-2 focus-visible:ring-offset-forest focus-visible:outline-none"
				>
					Começar agora
					<ArrowRight
						class="size-4 transition-transform duration-200 group-hover:translate-x-0.5"
						aria-hidden="true"
					/>
				</a>
				<a
					href={readmeUrl}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex h-12 items-center justify-center gap-2 rounded-[4px] border border-paper/25 px-7 text-sm font-semibold text-paper transition-colors duration-200 hover:border-paper/45 hover:bg-paper/10 focus-visible:ring-2 focus-visible:ring-flora-bright focus-visible:ring-offset-2 focus-visible:ring-offset-forest focus-visible:outline-none"
				>
					Ler a documentação
					<ArrowUpRight class="size-4" aria-hidden="true" />
					<span class="sr-only">(abre em nova aba)</span>
				</a>
			</div>

			<p class="mt-10 font-mono text-[10px] tracking-[0.18em] text-paper/55 uppercase">
				AGPL-3.0 · Rust + PostgreSQL · auto-hospedado
			</p>
		</Reveal>
	</div>
</section>
