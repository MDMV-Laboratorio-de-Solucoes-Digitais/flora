<script lang="ts">
	import {
		Bell,
		FolderLock,
		MessagesSquare,
		Search,
		ShieldCheck,
		SquareKanban
	} from '@lucide/svelte';
	import type { Component } from 'svelte';
	import Reveal from './Reveal.svelte';

	type Feature = {
		icon: Component;
		title: string;
		description: string;
		footer: string;
		wide?: boolean;
		tall?: boolean;
		chips?: string[];
	};

	const features: Feature[] = [
		{
			icon: MessagesSquare,
			title: 'Conversas que não se perdem',
			description:
				'Canais, conversas diretas e histórico pesquisável. As decisões ficam registradas, não espalhadas em grupos.',
			footer: 'histórico único',
			wide: true,
			chips: ['conversas', 'decisões', 'histórico']
		},
		{
			icon: SquareKanban,
			title: 'Tarefas com dono e prazo',
			description:
				'Cada demanda tem responsável, status e prazo. O gestor vê o andamento sem cobrar relatório.',
			footer: 'visão do gestor',
			tall: true
		},
		{
			icon: FolderLock,
			title: 'Arquivos organizados e protegidos',
			description: 'Contratos, propostas e documentos no lugar certo, com acesso por equipe.',
			footer: 'acesso por equipe'
		},
		{
			icon: Search,
			title: 'Busca que encontra tudo',
			description:
				'Procure em conversas, tarefas e arquivos. A informação deixa de depender da memória de alguém.',
			footer: 'busca interna'
		},
		{
			icon: ShieldCheck,
			title: 'Permissões claras',
			description:
				'Cada pessoa acessa o que precisa. Dados sensíveis ficam restritos a quem tem autorização.',
			footer: 'controle de acesso',
			wide: true,
			chips: ['permissões', 'equipes', 'acessos']
		},
		{
			icon: Bell,
			title: 'Avisos no momento certo',
			description:
				'Notificações de menções, prazos e aprovações. Os problemas aparecem antes de virarem incêndio.',
			footer: 'em tempo real'
		}
	];

	const kanbanColumns = ['a fazer', 'em curso', 'feito'] as const;
</script>

<section id="recursos" class="relative scroll-mt-24 bg-paper py-20 sm:py-28 lg:py-32">
	<div class="mx-auto w-full max-w-[1200px] px-5 sm:px-8">
		<Reveal>
			<p class="font-mono text-[10px] tracking-[0.24em] text-flora uppercase">Benefícios</p>
			<h2
				class="mt-4 font-display text-[clamp(2.1rem,4.4vw,3.8rem)] leading-[1.02] font-semibold tracking-[-0.03em] text-balance text-ink"
			>
				Menos ferramentas. Mais controle.
			</h2>
			<p class="mt-5 max-w-[62ch] text-[15px]/[1.75] text-ink-soft">
				O Flora Workspace organiza a informação que hoje vive em grupos, planilhas e e-mails. A
				equipe ganha tempo e o gestor enxerga o que está acontecendo.
			</p>
		</Reveal>

		<div class="mt-12 grid gap-4 md:grid-cols-2 lg:mt-14 lg:grid-cols-3">
			{#each features as feature, index (feature.title)}
				<Reveal
					delay={index * 60}
					class="h-full {feature.wide ? 'lg:col-span-2' : ''} {feature.tall ? 'lg:row-span-2' : ''}"
				>
					<article
						class="group flex h-full flex-col rounded-[6px] border border-hairline bg-paper p-6 transition-colors duration-200 hover:border-ink/25 sm:p-7"
					>
						<div class="flex items-start justify-between gap-4">
							<span
								class="flex size-9 items-center justify-center rounded-[4px] bg-paper-deep text-flora transition-colors duration-200 group-hover:text-forest"
							>
								<feature.icon class="size-[18px]" aria-hidden="true" />
							</span>
							<span class="font-mono text-[10px] tracking-[0.2em] text-ink/65">
								{(index + 1).toString().padStart(2, '0')}
							</span>
						</div>

						<h3
							class="mt-5 font-display text-[1.35rem] leading-[1.15] tracking-[-0.02em] text-ink sm:text-[1.45rem]"
						>
							{feature.title}
						</h3>
						<p class="mt-2 max-w-[46ch] text-[13.5px]/[1.65] text-ink-soft">
							{feature.description}
						</p>

						{#if feature.chips}
							<ul class="mt-5 flex flex-wrap gap-1.5">
								{#each feature.chips as chip (chip)}
									<li
										class="rounded-[4px] border border-hairline bg-paper-deep/60 px-2 py-1 font-mono text-[9px] tracking-[0.14em] text-ink/65 uppercase"
									>
										{chip}
									</li>
								{/each}
							</ul>
						{/if}

						{#if feature.tall}
							<div class="mt-6 hidden flex-1 gap-1.5 lg:grid lg:grid-cols-3" aria-hidden="true">
								{#each kanbanColumns as column, columnIndex (column)}
									<div
										class="flex flex-col gap-1.5 rounded-[4px] border border-hairline/60 bg-paper-deep/40 p-2"
									>
										<span class="font-mono text-[8px] tracking-[0.14em] text-ink/70 uppercase">
											{column}
										</span>
										{#each [0, 1, 2] as slot (slot)}
											<div class="rounded-[3px] border border-hairline/50 bg-paper p-1.5">
												<span
													class="block h-1.5 w-3/4 rounded-full {columnIndex === 1
														? 'bg-flora/30'
														: 'bg-flora/15'}"
												></span>
												<span class="mt-1 block h-1.5 w-1/2 rounded-full bg-ink/10"></span>
											</div>
										{/each}
									</div>
								{/each}
							</div>
						{/if}

						<div class="mt-auto pt-6">
							<div
								class="flex items-center gap-2 border-t border-hairline/70 pt-3 font-mono text-[10px] tracking-[0.14em] text-ink/65 uppercase"
							>
								<span class="size-1.5 rounded-full bg-flora" aria-hidden="true"></span>
								<span>{feature.footer}</span>
							</div>
						</div>
					</article>
				</Reveal>
			{/each}
		</div>
	</div>
</section>
