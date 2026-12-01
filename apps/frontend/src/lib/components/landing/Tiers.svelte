<script lang="ts">
	import Reveal from './Reveal.svelte';

	type Tier = {
		number: string;
		name: string;
		stack: string;
		tagline: string;
		detail: string;
		badge?: string;
	};

	const tiers: Tier[] = [
		{
			number: '01',
			name: 'Semente',
			stack: 'Conversas, tarefas, arquivos e busca',
			tagline: 'Para organizar a operação.',
			detail: 'Um ambiente único para a equipe sair das ferramentas soltas.',
			badge: 'Comece aqui'
		},
		{
			number: '02',
			name: 'Broto',
			stack: 'Tudo da Semente + notificações',
			tagline: 'Para ganhar velocidade.',
			detail: 'A equipe decide mais rápido com avisos e colaboração em tempo real.'
		},
		{
			number: '03',
			name: 'Bosque',
			stack: 'Tudo do Broto + acessos e busca avançada',
			tagline: 'Para acompanhar de perto.',
			detail: 'Permissões por equipe, arquivos dedicados e busca em todo o histórico.'
		},
		{
			number: '04',
			name: 'Floresta',
			stack: 'Tudo do Bosque + várias unidades',
			tagline: 'Para crescer com segurança.',
			detail: 'Múltiplas unidades, alta disponibilidade e acompanhamento da MDMV.'
		}
	];

	// Staggered desktop offsets; ignored below lg (spacer hidden).
	const offsets = ['lg:mt-[72px]', 'lg:mt-[48px]', 'lg:mt-[24px]', 'lg:mt-0'];
	const rungs = [0, 1, 2, 3];
</script>

<section id="escala" class="relative scroll-mt-24 bg-paper-deep py-20 text-ink sm:py-28 lg:py-32">
	<div class="mx-auto w-full max-w-[1200px] px-5 sm:px-8">
		<Reveal>
			<p class="font-mono text-[10px] tracking-[0.24em] text-flora uppercase">Crescer</p>
			<h2
				class="mt-4 font-display text-[clamp(2.1rem,4.4vw,3.8rem)] leading-[1.02] font-semibold tracking-[-0.03em] text-balance text-ink"
			>
				Comece como semente. Cresça como floresta.
			</h2>
			<p class="mt-5 max-w-[62ch] text-[15px]/[1.75] text-ink-soft">
				O Flora Workspace cresce junto com a empresa. Você começa pelo essencial e adiciona
				capacidade quando a operação pedir.
			</p>
		</Reveal>

		<div class="mt-12 grid gap-5 sm:grid-cols-2 lg:mt-16 lg:grid-cols-4 lg:gap-4">
			{#each tiers as tier, index (tier.name)}
				<Reveal class="h-full" delay={index * 70}>
					<div class="flex h-full flex-col">
						<div class="hidden lg:block {offsets[index]}" aria-hidden="true"></div>

						<article
							class="flex flex-1 flex-col rounded-[6px] border border-hairline bg-paper p-5 transition-colors duration-200 hover:border-ink/25"
						>
							<div class="flex min-h-5 items-center justify-between gap-3">
								<span class="font-mono text-[11px] tracking-[0.2em] text-flora">
									{tier.number}
								</span>
								{#if tier.badge}
									<span
										class="rounded-full border border-flora/25 bg-sprout-soft px-2.5 py-0.5 font-mono text-[9px] tracking-[0.14em] text-forest uppercase"
									>
										{tier.badge}
									</span>
								{:else}
									<span class="font-mono text-[9px] tracking-[0.16em] text-ink/60 uppercase">
										camada {tier.number}
									</span>
								{/if}
							</div>

							<h3 class="mt-6 font-display text-[1.9rem] leading-none tracking-[-0.02em]">
								{tier.name}
							</h3>

							<p class="mt-3 font-mono text-[10px]/[1.7] tracking-[0.06em] text-ink/60">
								{tier.stack}
							</p>

							<p class="mt-4 text-sm font-medium text-ink">{tier.tagline}</p>
							<p class="mt-1.5 pb-6 text-[13px]/[1.65] text-ink-soft">{tier.detail}</p>

							<div class="mt-auto border-t border-hairline/70 pt-4">
								<div class="flex items-end gap-1.5" aria-hidden="true">
									{#each rungs as rung, rungIndex (rung)}
										<span
											class="flex-1 rounded-[2px] {rungIndex <= index ? 'bg-flora' : 'bg-ink/10'}"
											style:height={`${10 + rungIndex * 7}px`}
										></span>
									{/each}
								</div>
								<div class="mt-2.5 flex items-center justify-between">
									<span class="font-mono text-[9px] tracking-[0.18em] text-ink/60 uppercase">
										camadas ativas
									</span>
									<span class="font-mono text-[9px] tracking-[0.14em] text-ink/60">
										0{index + 1}/04
									</span>
								</div>
								<span class="sr-only">Nível {index + 1} de 4 da escada Flora.</span>
							</div>
						</article>

						{#if index < tiers.length - 1}
							<div class="ml-6 h-6 w-px bg-ink/20 sm:hidden" aria-hidden="true"></div>
						{/if}
					</div>
				</Reveal>
			{/each}
		</div>

		<Reveal delay={120}>
			<div class="mt-14 border-t border-hairline pt-8">
				<p
					class="font-display text-[clamp(1.25rem,2.4vw,1.7rem)] leading-snug tracking-[-0.02em] text-balance text-ink"
				>
					O mesmo Flora Workspace. A mesma equipe.
					<em class="text-flora italic">Você decide quando cada camada entra.</em>
				</p>
				<p class="mt-3 max-w-[66ch] text-[13px]/[1.7] text-ink-soft">
					A MDMV ajuda a escolher o ponto de partida certo para a sua empresa.
				</p>
			</div>
		</Reveal>
	</div>
</section>
