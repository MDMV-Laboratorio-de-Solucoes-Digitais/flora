<script lang="ts">
	import { page } from '$app/state';
	import { ExternalLink } from '@lucide/svelte';

	import { loginHref } from '$lib/hostRouting';

	import FloraMark from './FloraMark.svelte';

	// O hostname é fixo durante a vida do footer (página pública única) — const basta.
	const loginUrl = loginHref(page.url.hostname);

	type FooterLink = {
		label: string;
		href: string;
		external?: boolean;
	};

	const repo = 'https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora';
	const contactUrl = 'https://mdmv.com.br/#contato';
	const mdmvMailto = 'mailto:contato@mdmv.com.br?subject=Quero%20implantar%20o%20Flora%20Workspace';
	const tiMailto =
		'mailto:contato@mdmv.com.br?subject=Flora%20Workspace%20-%20resumo%20para%20o%20TI&body=Ol%C3%A1%2C%0A%0AEstou%20avaliando%20o%20Flora%20Workspace%2C%20da%20MDMV.%20A%20ideia%20%C3%A9%20reunir%20conversas%2C%20tarefas%2C%20arquivos%20e%20busca%20em%20um%20s%C3%B3%20lugar%2C%20instalado%20no%20nosso%20ambiente.%0A%0APodemos%20conversar%20sobre%20uma%20avalia%C3%A7%C3%A3o%3F%0A%0AObrigado.';

	const columns: { title: string; links: FooterLink[] }[] = [
		{
			title: 'Solução',
			links: [
				{ label: 'Na prática', href: '#produto' },
				{ label: 'Benefícios', href: '#recursos' },
				{ label: 'Controle', href: '#arquitetura' },
				{ label: 'Crescer', href: '#escala' },
				{ label: 'Serviço', href: '#licenca' }
			]
		},
		{
			title: 'Fale com a MDMV',
			links: [
				{ label: 'Falar com a MDMV', href: contactUrl, external: true },
				{ label: 'Prefere e-mail?', href: mdmvMailto },
				{ label: 'Enviar resumo para o TI', href: tiMailto },
				{ label: 'Entrar', href: loginUrl }
			]
		},
		{
			title: 'Para o seu TI',
			links: [
				{ label: 'Baixar e instalar', href: `${repo}#readme`, external: true },
				{ label: 'GitHub', href: repo, external: true },
				{ label: 'Documentação', href: `${repo}/tree/main/docs`, external: true },
				{ label: 'Licença', href: `${repo}/blob/main/LICENSE`, external: true },
				{ label: 'Arquitetura', href: `${repo}/tree/main/docs/adr`, external: true }
			]
		}
	];

	const focusRing =
		'focus-visible:ring-2 focus-visible:ring-sprout focus-visible:ring-offset-2 focus-visible:ring-offset-forest focus-visible:outline-none';

	const linkClass = `inline-flex items-center gap-1.5 rounded-[2px] text-sm text-paper/75 transition-colors duration-200 hover:text-paper ${focusRing}`;
</script>

<footer class="border-t border-paper/12 bg-forest text-paper">
	<div class="mx-auto w-full max-w-[1200px] px-5 py-16 sm:px-8 sm:py-20">
		<div class="grid gap-12 lg:grid-cols-[1.4fr_2.4fr] lg:gap-16">
			<div>
				<div class="flex items-center gap-2.5">
					<FloraMark size={28} withWordmark={false} class="text-paper" />
					<span class="font-display text-lg font-semibold tracking-[-0.01em] text-paper">Flora</span
					>
					<span class="font-mono text-[9px] tracking-[0.2em] text-paper/55 uppercase"
						>Workspace</span
					>
				</div>

				<p class="mt-5 max-w-[34ch] text-sm/[1.7] text-paper/70">
					A plataforma de trabalho da sua empresa, com os dados sob o seu controle.
				</p>

				<p class="mt-6 font-mono text-[10px] tracking-[0.2em] text-sprout uppercase">
					código aberto (AGPL) · serviço opcional da MDMV
				</p>
			</div>

			<nav aria-label="Links do rodapé" class="grid gap-10 sm:grid-cols-3">
				{#each columns as column (column.title)}
					<div>
						<h2 class="font-mono text-[10px] tracking-[0.2em] text-paper/60 uppercase">
							{column.title}
						</h2>

						<ul class="mt-5 flex flex-col gap-2.5">
							{#each column.links as link (link.href)}
								<li>
									<a
										href={link.href}
										target={link.external ? '_blank' : undefined}
										rel={link.external ? 'noopener noreferrer' : undefined}
										class={linkClass}
									>
										{link.label}
										{#if link.label === 'GitHub'}
											<svg
												width="24"
												height="24"
												viewBox="0 0 24 24"
												fill="none"
												stroke="currentColor"
												stroke-width="1.6"
												stroke-linecap="round"
												stroke-linejoin="round"
												aria-hidden="true"
												focusable="false"
												class="size-3 shrink-0 opacity-60"
											>
												<path
													d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.403 5.403 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4"
												/>
												<path d="M9 18c-4.51 2-5-2-7-2" />
											</svg>
											<span class="sr-only">(abre em nova aba)</span>
										{:else if link.external}
											<ExternalLink class="size-3 shrink-0 opacity-60" aria-hidden="true" />
											<span class="sr-only">(abre em nova aba)</span>
										{/if}
									</a>
								</li>
							{/each}
						</ul>
					</div>
				{/each}
			</nav>
		</div>

		<div
			class="mt-14 flex flex-col gap-4 border-t border-paper/12 pt-6 sm:flex-row sm:items-center sm:justify-between"
		>
			<p class="text-xs/[1.6] text-paper/60">
				Flora Workspace é código aberto (AGPL). A MDMV oferece instalação, configuração e manutenção
				de servidores para PMEs.
			</p>
			<div class="flex flex-col gap-1 sm:flex-row sm:items-center sm:gap-6">
				<p
					class="font-mono text-[10px] tracking-[0.16em] whitespace-nowrap text-paper/60 uppercase"
				>
					© 2026 Flora Workspace
				</p>
				<p class="font-mono text-[10px] tracking-[0.08em] whitespace-nowrap text-paper/60">
					Feito para crescer devagar e durar.
				</p>
			</div>
		</div>
	</div>
</footer>
