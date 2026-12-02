<script lang="ts">
	import { ArrowUpRight } from '@lucide/svelte';
	import ContourField from './ContourField.svelte';
	import Reveal from './Reveal.svelte';

	const contactUrl = 'https://mdmv.com.br/#contato';
	const downloadUrl = 'https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora#readme';
	const tiMailto =
		'mailto:contato@mdmv.com.br?subject=Flora%20Workspace%20-%20resumo%20para%20o%20TI&body=Ol%C3%A1%2C%0A%0AEstou%20avaliando%20o%20Flora%20Workspace%2C%20da%20MDMV.%20A%20ideia%20%C3%A9%20reunir%20conversas%2C%20tarefas%2C%20arquivos%20e%20busca%20em%20um%20s%C3%B3%20lugar%2C%20instalado%20no%20nosso%20ambiente.%0A%0APodemos%20conversar%20sobre%20uma%20avalia%C3%A7%C3%A3o%3F%0A%0AObrigado.';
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
				Vamos conversar
			</p>

			<h2
				class="mt-5 font-display text-[clamp(2.6rem,6.4vw,5rem)] leading-[0.95] font-semibold tracking-[-0.035em] text-balance text-paper"
			>
				Pronto para colocar a operação no controle?
			</h2>

			<p class="mt-6 max-w-[48ch] text-[15px]/[1.75] text-paper/80 sm:text-base/[1.75]">
				O Flora é código aberto e gratuito para auto-hospedar. Se preferir, a MDMV instala,
				configura e mantém o servidor para a sua empresa.
			</p>

			<div class="mt-9 flex flex-col items-stretch gap-3 sm:flex-row sm:items-center">
				<a
					href={contactUrl}
					target="_blank"
					rel="noopener noreferrer"
					class="group inline-flex h-12 items-center justify-center gap-2 rounded-[4px] bg-paper px-7 text-sm font-semibold text-forest transition-colors duration-200 hover:bg-sprout-soft focus-visible:ring-2 focus-visible:ring-flora-bright focus-visible:ring-offset-2 focus-visible:ring-offset-forest focus-visible:outline-none"
				>
					Falar com a MDMV
					<ArrowUpRight
						class="size-4 transition-transform duration-200 group-hover:translate-x-0.5"
						aria-hidden="true"
					/>
					<span class="sr-only">(abre em nova aba)</span>
				</a>
				<a
					href={downloadUrl}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex h-12 items-center justify-center gap-2 rounded-[4px] border border-paper/25 px-7 text-sm font-semibold text-paper transition-colors duration-200 hover:border-paper/45 hover:bg-paper/10 focus-visible:ring-2 focus-visible:ring-flora-bright focus-visible:ring-offset-2 focus-visible:ring-offset-forest focus-visible:outline-none"
				>
					Baixar e instalar
					<span class="sr-only">(abre em nova aba)</span>
				</a>
			</div>

			<p class="mt-4 text-[13px]/[1.7] text-paper/70">
				<a
					href={tiMailto}
					class="inline-flex items-center gap-1.5 rounded-[2px] underline decoration-paper/25 underline-offset-4 transition-colors duration-200 hover:text-paper hover:decoration-paper/50 focus-visible:ring-2 focus-visible:ring-flora-bright focus-visible:ring-offset-2 focus-visible:ring-offset-forest focus-visible:outline-none"
				>
					Prefere o seu TI? Enviar resumo para o TI.
				</a>
			</p>

			<p class="mt-6 max-w-[42ch] text-[13px]/[1.7] text-paper/65">
				Sem compromisso. A conversa serve para entender se faz sentido para a sua operação.
			</p>

			<p class="mt-8 font-mono text-[10px] tracking-[0.18em] text-paper/55 uppercase">
				Flora Workspace · código aberto (AGPL) · serviço opcional da MDMV
			</p>
		</Reveal>
	</div>
</section>
