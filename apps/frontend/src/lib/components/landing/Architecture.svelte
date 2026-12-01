<script lang="ts">
	import { Lock, ShieldCheck, Users } from '@lucide/svelte';
	import type { Component } from 'svelte';
	import ContourField from './ContourField.svelte';
	import Reveal from './Reveal.svelte';

	type Layer = {
		index: string;
		label: string;
		role: string;
		caption: string;
		chips: string[];
		flow?: string;
	};

	const layers: Layer[] = [
		{
			index: '01',
			label: 'Sua equipe',
			role: 'quem usa',
			caption: 'Acesso pelo navegador ou pelo computador, com a mesma experiência para todo mundo.',
			chips: ['navegador', 'computador', 'mesma conta'],
			flow: 'acesso seguro'
		},
		{
			index: '02',
			label: 'MDMV (opcional)',
			role: 'quem pode cuidar',
			caption: 'Se você preferir, a MDMV instala, configura e mantém o servidor.',
			chips: ['instalação', 'manutenção', 'suporte'],
			flow: 'serviço opcional'
		},
		{
			index: '03',
			label: 'Sua empresa',
			role: 'onde fica',
			caption: 'Os servidores, o banco de dados e os arquivos ficam no ambiente que você controla.',
			chips: ['seus servidores', 'seus arquivos', 'seu histórico']
		}
	];

	const principles: { icon: Component; title: string; body: string }[] = [
		{
			icon: Lock,
			title: 'No seu ambiente',
			body: 'As conversas, tarefas e arquivos ficam no ambiente que você controla.'
		},
		{
			icon: Users,
			title: 'Acesso por pessoa',
			body: 'Cada pessoa vê o que precisa. Você define as permissões.'
		},
		{
			icon: ShieldCheck,
			title: 'A informação é sua',
			body: 'A informação fica no seu banco de dados. Se precisar mudar, ela continua acessível.'
		}
	];
</script>

<section
	id="arquitetura"
	class="relative scroll-mt-24 overflow-hidden bg-forest py-20 text-paper sm:py-28 lg:py-32"
>
	<ContourField
		tone="dark"
		class="absolute -top-[22%] -right-[32%] h-[140%] w-[95%] opacity-[0.12] sm:-right-[12%] sm:w-[68%]"
	/>

	<div class="relative mx-auto w-full max-w-[1200px] px-5 sm:px-8">
		<Reveal>
			<p class="font-mono text-[10px] tracking-[0.24em] text-flora-bright uppercase">Controle</p>
			<h2
				class="mt-4 font-display text-[clamp(2.1rem,4.4vw,3.8rem)] leading-[1.02] font-semibold tracking-[-0.03em] text-balance text-paper"
			>
				Os dados da sua empresa ficam na sua empresa.
			</h2>
			<p class="mt-5 max-w-[62ch] text-[15px]/[1.75] text-paper/70">
				O Flora roda no ambiente que você escolher. Você pode operar sozinho ou contar com a MDMV
				para instalar, configurar e manter.
			</p>
		</Reveal>

		<ol class="mt-12 list-none sm:mt-14">
			{#each layers as layer, index (layer.label)}
				<li>
					<Reveal delay={index * 80}>
						<div
							class="rounded-[6px] border border-paper/15 bg-forest-deep/50 px-5 py-5 sm:px-6 sm:py-6"
						>
							<div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
								<div class="flex items-baseline gap-3">
									<span class="font-mono text-[10px] tracking-[0.22em] text-flora-bright uppercase">
										{layer.index}
									</span>
									<h3 class="font-display text-[1.35rem] tracking-[-0.01em] text-paper">
										{layer.label}
									</h3>
								</div>
								<span class="font-mono text-[9px] tracking-[0.18em] text-paper/55 uppercase">
									{layer.role}
								</span>
							</div>

							<p class="mt-2 max-w-[58ch] text-[13.5px]/[1.65] text-paper/70">
								{layer.caption}
							</p>

							<ul class="mt-4 flex flex-wrap gap-1.5">
								{#each layer.chips as chip (chip)}
									<li
										class="rounded-[4px] border border-paper/15 px-2.5 py-1 font-mono text-[10px] tracking-[0.1em] text-paper/85"
									>
										{chip}
									</li>
								{/each}
							</ul>
						</div>

						{#if layer.flow}
							<div class="flex flex-col items-center py-1" aria-hidden="true">
								<span class="h-5 w-px bg-paper/20"></span>
								<span
									class="my-1 rounded-full border border-paper/15 bg-forest px-2.5 py-0.5 font-mono text-[8px] tracking-[0.16em] text-flora-bright uppercase"
								>
									{layer.flow}
								</span>
								<span class="h-5 w-px bg-paper/20"></span>
							</div>
						{/if}
					</Reveal>
				</li>
			{/each}
		</ol>

		<Reveal delay={80}>
			<ul
				class="mt-14 grid gap-x-8 gap-y-10 border-t border-paper/15 pt-10 sm:grid-cols-3 sm:pt-12"
			>
				{#each principles as principle (principle.title)}
					<li>
						<span
							class="flex size-9 items-center justify-center rounded-[4px] border border-paper/15 text-flora-bright"
						>
							<principle.icon class="size-[18px]" aria-hidden="true" />
						</span>
						<h3 class="mt-4 font-display text-[1.2rem] tracking-[-0.01em] text-paper">
							{principle.title}
						</h3>
						<p class="mt-2 text-[13px]/[1.7] text-paper/70">{principle.body}</p>
					</li>
				{/each}
			</ul>
		</Reveal>
	</div>
</section>
