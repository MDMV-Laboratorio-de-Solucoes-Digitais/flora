<script lang="ts">
	import { ArrowUpRight, Check } from '@lucide/svelte';
	import Reveal from './Reveal.svelte';

	const contactUrl = 'https://mdmv.com.br/#contato';
	const downloadUrl = 'https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora#readme';
	const githubUrl = 'https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora';
	const tiMailto =
		'mailto:contato@mdmv.com.br?subject=Flora%20Workspace%20-%20resumo%20para%20o%20TI&body=Ol%C3%A1%2C%0A%0AEstou%20avaliando%20o%20Flora%20Workspace%2C%20da%20MDMV.%20A%20ideia%20%C3%A9%20reunir%20conversas%2C%20tarefas%2C%20arquivos%20e%20busca%20em%20um%20s%C3%B3%20lugar%2C%20instalado%20no%20nosso%20ambiente.%0A%0APodemos%20conversar%20sobre%20uma%20avalia%C3%A7%C3%A3o%3F%0A%0AObrigado.';

	const steps = [
		{
			title: 'Instalação e configuração',
			detail: 'Colocamos o Flora no seu servidor, com acesso e backups configurados.'
		},
		{
			title: 'Manutenção do servidor',
			detail: 'Cuidamos das atualizações, do monitoramento e do suporte no dia a dia.'
		},
		{
			title: 'Treinamento da equipe',
			detail: 'Sua equipe começa usando com segurança.'
		}
	];

	const plan = [
		{ title: 'Diagnóstico', detail: 'Entendemos a operação e o que precisa mudar.' },
		{
			title: 'Instalação e configuração',
			detail: 'Colocamos o Flora no seu servidor, com acesso e backups.'
		},
		{ title: 'Migração', detail: 'Trazemos conversas, tarefas e arquivos importantes.' },
		{ title: 'Treinamento', detail: 'Sua equipe aprende a usar no dia a dia.' },
		{ title: 'Manutenção', detail: 'Cuidamos das atualizações, do servidor e do suporte.' }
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
			<p class="font-mono text-[10px] tracking-[0.24em] text-flora uppercase">Serviço opcional</p>
			<h2
				class="mt-4 font-display text-[clamp(2.1rem,4.4vw,3.8rem)] leading-[1.02] font-semibold tracking-[-0.03em] text-balance text-ink"
			>
				O Flora é seu. A MDMV ajuda se você quiser.
			</h2>
			<p class="mt-5 max-w-[62ch] text-[15px]/[1.75] text-ink-soft">
				O Flora é código aberto e gratuito para auto-hospedar. Se a sua equipe prefere não cuidar do
				servidor, a MDMV instala, configura e mantém a operação para você.
			</p>

			<ul class="mt-8 space-y-4 border-t border-hairline pt-6">
				{#each steps as item (item.title)}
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
					href={contactUrl}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex h-12 items-center gap-2 rounded-[4px] bg-flora px-6 text-sm font-semibold text-paper transition-colors duration-200 hover:bg-forest focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none"
				>
					Falar com a MDMV
					<ArrowUpRight class="size-4" aria-hidden="true" />
					<span class="sr-only">(abre em nova aba)</span>
				</a>
				<a
					href={downloadUrl}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex h-12 items-center gap-2 rounded-[4px] border border-hairline px-6 text-sm font-semibold text-ink transition-colors duration-200 hover:border-ink/30 hover:bg-paper-deep focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none"
				>
					Baixar e instalar
					<span class="sr-only">(abre em nova aba)</span>
				</a>
			</div>

			<p class="mt-4 text-[13px]/[1.7] text-ink-soft">
				<a
					href={tiMailto}
					class="inline-flex items-center gap-1.5 rounded-[2px] underline decoration-ink/25 underline-offset-4 transition-colors duration-200 hover:text-ink hover:decoration-ink/45 focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none"
				>
					Prefere envolver o seu TI? Enviar resumo para o TI.
				</a>
			</p>

			<p class="mt-6 text-[13px]/[1.7] text-ink-soft">
				Código aberto e auditável. O projeto está no GitHub para o seu time de TI.
				<a
					href={githubUrl}
					target="_blank"
					rel="noopener noreferrer"
					class="ml-1 inline-flex items-center gap-1.5 rounded-[2px] font-semibold text-flora underline decoration-flora/30 underline-offset-4 transition-colors duration-200 hover:text-forest hover:decoration-forest/40 focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none"
				>
					{@render githubMark()}
					Ver no GitHub
					<span class="sr-only">(abre em nova aba)</span>
				</a>
			</p>
		</Reveal>

		<Reveal delay={100}>
			<div
				class="overflow-hidden rounded-[6px] border border-forest-deep bg-forest text-paper shadow-[0_1px_0_rgba(11,31,23,0.04),0_22px_50px_-34px_rgba(4,35,27,0.45)]"
			>
				<div class="flex items-center justify-between gap-3 border-b border-paper/10 px-5 py-3">
					<span class="font-mono text-[9px] tracking-[0.16em] text-paper/70 uppercase">
						Serviço da MDMV
					</span>
					<span
						class="rounded-full border border-paper/20 px-2.5 py-0.5 font-mono text-[9px] tracking-[0.16em] text-paper/70 uppercase"
					>
						Opcional
					</span>
				</div>

				<ol class="divide-y divide-paper/10">
					{#each plan as item, index (item.title)}
						<li class="flex gap-4 px-5 py-4">
							<span class="shrink-0 font-mono text-[10px] tracking-[0.14em] text-sprout">
								{String(index + 1).padStart(2, '0')}
							</span>
							<div>
								<span class="block text-sm font-semibold text-paper">{item.title}</span>
								<span class="mt-1 block text-[13px]/[1.6] text-paper/65">{item.detail}</span>
							</div>
						</li>
					{/each}
				</ol>

				<div
					class="flex flex-wrap items-center justify-between gap-2 border-t border-paper/10 px-5 py-3 font-mono text-[9px] tracking-[0.14em] text-paper/50 uppercase"
				>
					<span>Instalação, configuração e manutenção</span>
					<span>O Flora continua seu</span>
				</div>
			</div>
		</Reveal>
	</div>
</section>
