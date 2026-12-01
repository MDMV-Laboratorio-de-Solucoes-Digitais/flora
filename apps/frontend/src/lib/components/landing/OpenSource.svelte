<script lang="ts">
	import { ArrowUpRight, Check } from '@lucide/svelte';
	import Reveal from './Reveal.svelte';

	const githubUrl = 'https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora';
	const licenseUrl =
		'https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/blob/main/LICENSE';

	const guarantees = [
		{
			title: 'Código auditável',
			detail: 'Cada linha está no repositório. Leia, compile e verifique o que roda.'
		},
		{
			title: 'Sem telemetria obrigatória',
			detail: 'Nenhum dado sai da sua infraestrutura sem você configurar.'
		},
		{
			title: 'Deploy no seu VPS',
			detail: 'Docker Compose e binários Rust. Sem SaaS no caminho.'
		}
	];
</script>

{#snippet githubMark()}
	<svg viewBox="0 0 24 24" class="size-4" fill="currentColor" aria-hidden="true" focusable="false">
		<path
			d="M12 .5C5.73.5.5 5.73.5 12c0 5.08 3.29 9.39 7.86 10.91.58.11.79-.25.79-.56 0-.28-.01-1.02-.02-2-3.2.7-3.88-1.54-3.88-1.54-.53-1.34-1.29-1.7-1.29-1.7-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.23-1.28-5.23-5.7 0-1.26.45-2.29 1.19-3.1-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18.92-.26 1.9-.39 2.88-.39s1.96.13 2.88.39c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.11 3.05.74.81 1.19 1.84 1.19 3.1 0 4.43-2.69 5.41-5.25 5.69.41.35.78 1.05.78 2.12 0 1.53-.01 2.77-.01 3.15 0 .31.21.67.8.56A11.51 11.51 0 0 0 23.5 12C23.5 5.73 18.27.5 12 .5Z"
		/>
	</svg>
{/snippet}

<section id="licenca" class="relative scroll-mt-24 bg-paper py-20 text-ink sm:py-28 lg:py-32">
	<div
		class="mx-auto grid w-full max-w-[1200px] gap-12 px-5 sm:px-8 lg:grid-cols-[1fr_0.94fr] lg:items-center lg:gap-16"
	>
		<Reveal>
			<p class="font-mono text-[10px] tracking-[0.24em] text-flora uppercase">Licença</p>
			<h2
				class="mt-4 font-display text-[clamp(2.1rem,4.4vw,3.8rem)] leading-[1.02] font-semibold tracking-[-0.03em] text-balance text-ink"
			>
				A licença é o contrato.
			</h2>
			<p class="mt-5 max-w-[62ch] text-[15px]/[1.75] text-ink-soft">
				Flora é AGPL-3.0. Audite o código, hospede na sua infraestrutura, modifique o que precisar e
				distribua com as mesmas liberdades.
			</p>

			<ul class="mt-8 space-y-4 border-t border-hairline pt-6">
				{#each guarantees as item (item.title)}
					<li class="flex gap-3">
						<span
							class="mt-0.5 flex size-5 shrink-0 items-center justify-center rounded-full border border-flora/25 bg-sprout-soft text-flora"
							aria-hidden="true"
						>
							<Check class="size-3" />
						</span>
						<div>
							<span class="block text-sm font-semibold text-ink">{item.title}</span>
							<span class="mt-0.5 block text-[13px]/[1.6] text-ink-soft">{item.detail}</span>
						</div>
					</li>
				{/each}
			</ul>

			<div class="mt-9 flex flex-wrap items-center gap-3">
				<a
					href={githubUrl}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex h-12 items-center gap-2 rounded-[4px] bg-flora px-6 text-sm font-semibold text-paper transition-colors duration-200 hover:bg-forest focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none"
				>
					{@render githubMark()}
					Ver no GitHub
					<span class="sr-only">(abre em nova aba)</span>
				</a>
				<a
					href={licenseUrl}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex h-12 items-center gap-2 rounded-[4px] border border-hairline px-6 text-sm font-semibold text-ink transition-colors duration-200 hover:border-ink/30 hover:bg-paper-deep focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none"
				>
					Ler a licença
					<ArrowUpRight class="size-4" aria-hidden="true" />
					<span class="sr-only">(abre em nova aba)</span>
				</a>
			</div>
		</Reveal>

		<Reveal delay={100}>
			<div
				class="overflow-hidden rounded-[6px] border border-forest-deep bg-forest text-paper shadow-[0_1px_0_rgba(11,31,23,0.04),0_22px_50px_-34px_rgba(4,35,27,0.45)]"
			>
				<div class="flex items-center justify-between gap-3 border-b border-paper/10 px-5 py-3">
					<div class="flex items-center gap-1.5" aria-hidden="true">
						<span class="size-2 rounded-full bg-paper/25"></span>
						<span class="size-2 rounded-full bg-paper/15"></span>
						<span class="size-2 rounded-full bg-paper/10"></span>
					</div>
					<span
						class="rounded-full border border-paper/20 px-2.5 py-0.5 font-mono text-[9px] tracking-[0.16em] text-paper/70 uppercase"
					>
						AGPL-3.0
					</span>
				</div>

				<pre
					class="overflow-x-auto px-5 py-5 font-mono text-[11px]/[2.05] text-paper sm:text-xs/[2.1]"><code
						><span class="text-paper/60">$</span> docker compose up -d postgres
<span class="text-paper/60">$</span> cargo run -p flora-api
<span class="text-sprout"
							># ✓ flora-api em <span class="text-flora-bright">http://127.0.0.1:3000</span></span
						></code
					></pre>

				<div
					class="flex items-center justify-between gap-3 border-t border-paper/10 px-5 py-3 font-mono text-[9px] tracking-[0.14em] text-paper/50 uppercase"
				>
					<span>1 VPS · 2 comandos</span>
					<span>sem lock-in</span>
				</div>
			</div>
		</Reveal>
	</div>
</section>
