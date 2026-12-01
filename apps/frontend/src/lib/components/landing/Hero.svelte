<script lang="ts">
	import {
		ArrowRight,
		ArrowUpRight,
		Check,
		CheckSquare,
		FileText,
		MessagesSquare
	} from '@lucide/svelte';
	import ContourField from './ContourField.svelte';
	import FloraMark from './FloraMark.svelte';

	const trust = [
		{ label: 'Licença', value: 'AGPL-3.0' },
		{ label: 'Núcleo', value: 'Rust + Axum' },
		{ label: 'Dados', value: 'PostgreSQL 18' },
		{ label: 'Saída', value: 'Zero lock-in' }
	];

	const cards = [
		{
			icon: MessagesSquare,
			label: 'Mensagens',
			title: '# geral',
			detail: '“Bem-vindo à Acme.”',
			meta: 'ws · tempo real'
		},
		{
			icon: CheckSquare,
			label: 'Tarefas',
			title: 'Fechar a Fase 0',
			detail: 'Prioridade alta · Alice',
			meta: 'kanban · rbac'
		},
		{
			icon: FileText,
			label: 'Arquivos',
			title: 'contrato.pdf',
			detail: 'Streaming local · 2,4 MB',
			meta: 'sha-256 verificado'
		}
	] as const;

	const cardPositions = [
		'lg:absolute lg:top-[2%] lg:left-0 lg:w-[47%]',
		'lg:absolute lg:top-[3%] lg:right-0 lg:w-[47%]',
		'lg:absolute lg:bottom-[2%] lg:left-1/2 lg:w-[47%] lg:-translate-x-1/2'
	] as const;
</script>

<section class="relative isolate overflow-hidden bg-paper text-ink">
	<div
		class="pointer-events-none absolute inset-0 [background-image:radial-gradient(rgba(11,31,23,0.35)_1px,transparent_1px)] [mask-image:radial-gradient(ellipse_at_top_left,black,transparent_62%)] [background-size:24px_24px] opacity-[0.22]"
		aria-hidden="true"
	></div>

	<div
		class="relative mx-auto grid w-full max-w-[1200px] gap-14 px-5 pt-14 pb-20 sm:px-8 sm:pt-20 lg:grid-cols-[1.06fr_0.94fr] lg:items-center lg:gap-10 lg:pt-24 lg:pb-28"
	>
		<div>
			<p class="font-mono text-[10px] tracking-[0.26em] text-flora uppercase sm:text-[11px]">
				Suíte corporativa auto-hospedada · AGPL-3.0
			</p>

			<h1
				class="mt-6 font-display text-[clamp(3.1rem,7.4vw,6.4rem)] leading-[0.9] font-semibold tracking-[-0.035em] text-balance text-ink"
			>
				Cresça sem<br />
				pedir <em class="text-flora italic">licença</em>.
			</h1>

			<p class="mt-7 max-w-[54ch] text-[15px]/[1.75] text-ink-soft sm:text-base/relaxed">
				Flora é a suíte corporativa que reúne mensagens, tarefas, arquivos e busca em uma base Rust
				que você controla. Do primeiro servidor à floresta inteira — sem trocar de stack, sem
				entregar os dados.
			</p>

			<div class="mt-9 flex flex-wrap items-center gap-3">
				<a
					href="/login"
					class="group inline-flex h-12 w-full items-center justify-center gap-2 rounded-[4px] bg-flora px-6 text-sm font-semibold text-paper transition-colors duration-200 hover:bg-forest focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none sm:w-auto"
				>
					Começar agora
					<ArrowRight
						class="size-4 transition-transform duration-200 group-hover:translate-x-0.5"
					/>
				</a>
				<a
					href="#arquitetura"
					class="inline-flex h-12 w-full items-center justify-center gap-2 rounded-[4px] border border-hairline px-6 text-sm font-semibold text-ink transition-colors duration-200 hover:border-ink/30 hover:bg-paper-deep focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none sm:w-auto"
				>
					Ver a arquitetura
					<ArrowUpRight class="size-4" />
				</a>
			</div>

			<dl
				class="mt-12 grid grid-cols-2 gap-x-6 gap-y-5 border-t border-hairline pt-6 sm:grid-cols-4"
			>
				{#each trust as item (item.label)}
					<div>
						<dt class="font-mono text-[9px] tracking-[0.2em] text-ink/70 uppercase">
							{item.label}
						</dt>
						<dd class="mt-1 text-sm font-medium text-ink">{item.value}</dd>
					</div>
				{/each}
			</dl>
		</div>

		<div class="relative mx-auto w-full max-w-[520px] lg:mx-0">
			<ContourField class="absolute -inset-10 h-[calc(100%+5rem)] w-[calc(100%+5rem)] opacity-70" />

			<div class="relative flex flex-col gap-4 lg:block lg:aspect-square">
				<div
					class="relative z-10 overflow-hidden rounded-[6px] border border-hairline bg-paper p-5 shadow-[0_1px_0_rgba(11,31,23,0.04),0_22px_50px_-34px_rgba(4,35,27,0.45)] lg:absolute lg:top-1/2 lg:left-1/2 lg:w-[62%] lg:-translate-x-1/2 lg:-translate-y-1/2"
				>
					<div class="flex items-center justify-between">
						<FloraMark withWordmark={false} size={30} class="text-flora" />
						<span class="font-mono text-[9px] tracking-[0.18em] text-ink/70 uppercase"
							>flora/core</span
						>
					</div>
					<p class="mt-5 font-display text-[1.6rem] leading-[1.05] tracking-[-0.02em]">
						Uma raiz.<br />Todos os módulos.
					</p>
					<div class="mt-5 flex items-center gap-2 font-mono text-[10px] text-ink/70">
						<span class="size-1.5 rounded-full bg-flora-bright"></span>
						operacional
					</div>
				</div>

				{#each cards as card, index (card.label)}
					<div
						class="relative z-10 rounded-[6px] border border-hairline bg-paper/95 p-4 shadow-[0_1px_0_rgba(11,31,23,0.04),0_18px_40px_-30px_rgba(4,35,27,0.4)] backdrop-blur-sm {cardPositions[
							index
						]}"
					>
						<div class="flex items-center gap-2">
							<card.icon class="size-4 text-flora" />
							<span class="font-mono text-[9px] tracking-[0.18em] text-ink/70 uppercase"
								>{card.label}</span
							>
						</div>
						<p class="mt-2 text-sm font-semibold text-ink">{card.title}</p>
						<p class="mt-0.5 text-xs text-ink/70">{card.detail}</p>
						<div
							class="mt-3 flex items-center justify-between border-t border-hairline/70 pt-2 font-mono text-[9px] tracking-[0.12em] text-ink/70 uppercase"
						>
							<span>{card.meta}</span>
							<Check class="size-3 text-flora" />
						</div>
					</div>
				{/each}
			</div>
		</div>
	</div>
</section>
