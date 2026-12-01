<script lang="ts">
	import { Braces, GitBranch, Lock } from '@lucide/svelte';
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
			label: 'Experiência',
			role: 'superfície',
			caption: 'Uma interface, duas superfícies: o navegador e o desktop, com o mesmo núcleo.',
			chips: ['Web', 'Tauri', 'Svelte 5'],
			flow: 'http · websocket'
		},
		{
			index: '02',
			label: 'Aplicação',
			role: 'núcleo',
			caption:
				'O domínio em Rust expõe contratos por trait; a borda HTTP fala Axum e autentica cada sessão.',
			chips: ['Flora API', 'Rust + Axum', 'OIDC', 'RBAC', 'WebSocket'],
			flow: 'sqlx · postgres'
		},
		{
			index: '03',
			label: 'Dados',
			role: 'persistência',
			caption:
				'Postgres é a fonte da verdade. Os serviços auxiliares entram só quando a escala pede.',
			chips: ['PostgreSQL 18', 'SQLx', 'Valkey', 'RustFS', 'Meilisearch', 'ZITADEL']
		}
	];

	const principles: { icon: Component; title: string; body: string }[] = [
		{
			icon: Lock,
			title: 'Sem SaaS no caminho',
			body: 'Nenhuma requisição da sua equipe passa por um servidor que você não opera.'
		},
		{
			icon: Braces,
			title: 'Contratos por trait',
			body: 'Cada módulo depende de interfaces, não de implementações — trocar um serviço não reescreve o núcleo.'
		},
		{
			icon: GitBranch,
			title: 'Migrações auditáveis',
			body: 'O schema evolui em migrações versionadas no repositório, revisáveis como qualquer outro código.'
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
			<p class="font-mono text-[10px] tracking-[0.24em] text-flora-bright uppercase">Arquitetura</p>
			<h2
				class="mt-4 font-display text-[clamp(2.1rem,4.4vw,3.8rem)] leading-[1.02] font-semibold tracking-[-0.03em] text-balance text-paper"
			>
				Soberania não é um recurso. É a fundação.
			</h2>
			<p class="mt-5 max-w-[62ch] text-[15px]/[1.75] text-paper/70">
				A stack inteira roda no seu servidor. O caminho entre a sua equipe e os seus dados não passa
				por SaaS.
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
