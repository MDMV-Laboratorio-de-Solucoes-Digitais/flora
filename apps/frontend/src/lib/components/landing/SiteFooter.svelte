<script lang="ts">
	import { ExternalLink } from '@lucide/svelte';
	import FloraMark from './FloraMark.svelte';

	type FooterLink = {
		label: string;
		href: string;
		external?: boolean;
	};

	const repo = 'https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora';

	const columns: { title: string; links: FooterLink[] }[] = [
		{
			title: 'Produto',
			links: [
				{ label: 'Produto', href: '#produto' },
				{ label: 'Recursos', href: '#recursos' },
				{ label: 'Arquitetura', href: '#arquitetura' },
				{ label: 'Escala', href: '#escala' },
				{ label: 'Licença', href: '#licenca' }
			]
		},
		{
			title: 'Projeto',
			links: [
				{ label: 'README', href: `${repo}#readme`, external: true },
				{
					label: 'Licença AGPL-3.0',
					href: `${repo}/blob/main/LICENSE`,
					external: true
				}
			]
		},
		{
			title: 'Comunidade',
			links: [
				{ label: 'Abrir uma issue', href: `${repo}/issues`, external: true },
				{ label: 'ADRs', href: `${repo}/tree/main/docs/adr`, external: true }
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
				<FloraMark size={28} class="text-paper" />

				<p class="mt-5 max-w-[34ch] text-sm/[1.7] text-paper/70">
					Flora é software livre sob AGPL-3.0. Uma suíte corporativa em Rust e PostgreSQL que roda
					no seu servidor.
				</p>

				<p class="mt-6 font-mono text-[10px] tracking-[0.2em] text-sprout uppercase">
					auto-hospedado · zero lock-in
				</p>
			</div>

			<nav aria-label="Links do rodapé" class="grid gap-10 sm:grid-cols-3">
				{#each columns as column (column.title)}
					<div>
						<h2 class="font-mono text-[10px] tracking-[0.2em] text-paper/60 uppercase">
							{column.title}
						</h2>

						{#if column.title === 'Projeto'}
							<a
								href={repo}
								target="_blank"
								rel="noopener noreferrer"
								class="mt-5 inline-flex items-center gap-2 rounded-[2px] text-sm font-semibold text-paper transition-colors duration-200 hover:text-sprout {focusRing}"
							>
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
									class="shrink-0"
								>
									<path
										d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.403 5.403 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4"
									/>
									<path d="M9 18c-4.51 2-5-2-7-2" />
								</svg>
								GitHub
								<span class="sr-only">(abre em nova aba)</span>
							</a>
						{/if}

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
										{#if link.external}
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
			class="mt-14 flex flex-col gap-2 border-t border-paper/12 pt-6 sm:flex-row sm:items-center sm:justify-between"
		>
			<p class="font-mono text-[10px] tracking-[0.16em] text-paper/60 uppercase">
				© 2026 Flora · AGPL-3.0
			</p>
			<p class="font-mono text-[10px] tracking-[0.08em] text-paper/60">
				Feito para crescer devagar e durar.
			</p>
		</div>
	</div>
</footer>
