<script lang="ts">
	import {
		ChevronRight,
		CircleCheck,
		FileText,
		FolderOpen,
		Hash,
		ListChecks,
		MessageSquare,
		Paperclip,
		Search,
		Send
	} from '@lucide/svelte';
	import Reveal from './Reveal.svelte';
	import type { Component } from 'svelte';

	type TabId = 'conversas' | 'tarefas' | 'arquivos' | 'busca';

	const tabs = [
		{ id: 'conversas', label: 'Conversas', icon: MessageSquare },
		{ id: 'tarefas', label: 'Tarefas', icon: ListChecks },
		{ id: 'arquivos', label: 'Arquivos', icon: FolderOpen },
		{ id: 'busca', label: 'Busca', icon: Search }
	] as const satisfies readonly { id: TabId; label: string; icon: Component }[];

	const messages = [
		{
			name: 'Alice',
			initials: 'AL',
			time: '09:14',
			text: 'Bem-vindo à Acme. O schema da Fase 0 está no ar.',
			self: false
		},
		{
			name: 'Bob',
			initials: 'BO',
			time: '09:16',
			text: 'Consegui subir o WebSocket em staging.',
			self: false
		},
		{
			name: 'Você',
			initials: 'VC',
			time: '09:18',
			text: 'Ótimo — vou revisar as migrações hoje.',
			self: true
		}
	];

	const kanban = [
		{
			title: 'A fazer',
			dot: 'bg-ink/25',
			cards: [
				{ title: 'Migrar auth para RBAC', owner: 'Alice' },
				{ title: 'Revisar ADR-011', owner: 'Bob' }
			]
		},
		{
			title: 'Em andamento',
			dot: 'bg-flora',
			cards: [
				{ title: 'Fechar a Fase 0', owner: 'Você' },
				{ title: 'Índices de busca', owner: 'Alice' }
			]
		},
		{
			title: 'Feito',
			dot: 'bg-flora-bright',
			cards: [
				{ title: 'Schema de arquivos', owner: 'Bob' },
				{ title: 'Heartbeat do WebSocket', owner: 'Alice' }
			]
		}
	] as const;

	const files = [
		{ name: 'contrato-fase-0.pdf', size: '2,4 MB', date: '12 nov' },
		{ name: 'schema-fase-0.sql', size: '18 KB', date: '10 nov' },
		{ name: 'ata-31-out.md', size: '6 KB', date: '09 nov' },
		{ name: 'topologia.svg', size: '42 KB', date: '08 nov' }
	] as const;

	const results = [
		{ title: 'Fechar a Fase 0', crumbs: ['Tarefas', 'Projeto Acme'], accent: 'Fase 0' },
		{ title: 'Plano da Fase 0', crumbs: ['Conversas', '# geral'], accent: 'Fase 0' },
		{ title: 'ADR-004: Postgres como fonte única', crumbs: ['Arquivos', 'docs/adr'], accent: null }
	] as const;

	let active = $state<TabId>('conversas');

	function nextIndex(key: string, current: number, length: number): number | null {
		switch (key) {
			case 'ArrowRight': {
				return (current + 1) % length;
			}
			case 'ArrowLeft': {
				return (current - 1 + length) % length;
			}
			case 'Home': {
				return 0;
			}
			case 'End': {
				return length - 1;
			}
			default: {
				return null;
			}
		}
	}

	function onKeydown(event: KeyboardEvent) {
		const ids = tabs.map((tab) => tab.id);
		const next = nextIndex(event.key, ids.indexOf(active), ids.length);
		if (next === null) return;

		event.preventDefault();
		active = ids[next];
		document.querySelector<HTMLElement>(`#tab-${ids[next]}`)?.focus();
	}
</script>

<section id="produto" class="relative scroll-mt-24 bg-paper-deep py-20 sm:py-28 lg:py-32">
	<div class="mx-auto w-full max-w-[1200px] px-5 sm:px-8">
		<Reveal>
			<div class="max-w-[760px]">
				<p class="font-mono text-[10px] tracking-[0.24em] text-flora uppercase">O dia a dia</p>
				<h2
					class="mt-4 font-display text-[clamp(2.1rem,4.4vw,3.8rem)] leading-[1.02] font-semibold tracking-[-0.03em] text-balance text-ink"
				>
					Tudo o que a sua equipe faz, no mesmo solo.
				</h2>
				<p class="mt-5 max-w-[62ch] text-[15px]/[1.75] text-ink-soft">
					Conversas, tarefas, arquivos e busca compartilham o mesmo contexto — e a mesma base de
					dados que você hospeda.
				</p>
			</div>
		</Reveal>

		<Reveal delay={80}>
			<div class="mt-10 sm:mt-12">
				<div class="-mx-5 overflow-x-auto overscroll-x-contain px-5 pb-1 sm:mx-0 sm:px-0">
					<div
						role="tablist"
						aria-label="Prévia do produto"
						tabindex="-1"
						class="flex w-max gap-1 rounded-[6px] border border-hairline bg-paper p-1"
						onkeydown={onKeydown}
					>
						{#each tabs as tab (tab.id)}
							<button
								type="button"
								role="tab"
								id="tab-{tab.id}"
								aria-selected={active === tab.id}
								aria-controls="panel-{tab.id}"
								tabindex={active === tab.id ? 0 : -1}
								onclick={() => (active = tab.id)}
								class="inline-flex h-10 items-center gap-1.5 rounded-[4px] px-3 font-mono text-[10px] tracking-[0.12em] whitespace-nowrap uppercase transition-colors duration-200 focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none sm:px-4 sm:text-[11px] {active ===
								tab.id
									? 'bg-forest text-paper'
									: 'text-ink-soft hover:bg-paper-deep hover:text-ink'}"
							>
								<tab.icon class="size-3.5" aria-hidden="true" />
								{tab.label}
							</button>
						{/each}
					</div>
				</div>

				<div
					class="rounded-[6px] border border-hairline bg-paper p-2 shadow-[0_1px_0_rgba(11,31,23,0.04),0_22px_50px_-34px_rgba(4,35,27,0.45)] sm:p-3"
				>
					<!-- Conversas -->
					<div
						role="tabpanel"
						id="panel-conversas"
						aria-labelledby="tab-conversas"
						hidden={active !== 'conversas'}
						tabindex={0}
						class="min-h-[320px] p-2 focus-visible:ring-2 focus-visible:ring-flora focus-visible:outline-none focus-visible:ring-inset sm:p-3"
					>
						<div class="flex items-center justify-between gap-3 border-b border-hairline px-2 pb-3">
							<div class="flex items-center gap-2 text-sm font-semibold text-ink">
								<Hash class="size-4 text-flora" aria-hidden="true" />
								geral
							</div>
							<span
								class="rounded-full border border-hairline bg-paper-deep px-2.5 py-1 font-mono text-[9px] tracking-[0.14em] text-ink/65 uppercase"
							>
								ws · tempo real
							</span>
						</div>
						<ul class="mt-2 space-y-0.5">
							{#each messages as message (message.name)}
								<li class="flex gap-2.5 rounded-[4px] px-2 py-2.5 hover:bg-paper-deep/60">
									<span
										class="flex size-7 shrink-0 items-center justify-center rounded-full font-mono text-[10px] {message.self
											? 'bg-forest text-paper'
											: 'bg-sprout-soft text-forest'}"
										aria-hidden="true">{message.initials}</span
									>
									<div class="min-w-0">
										<p class="flex items-baseline gap-2">
											<span class="text-xs font-semibold text-ink">{message.name}</span>
											<span class="font-mono text-[9px] text-ink/60">{message.time}</span>
										</p>
										<p class="mt-0.5 text-xs/[1.6] text-ink-soft">{message.text}</p>
									</div>
								</li>
							{/each}
						</ul>
						<div
							class="mt-3 flex items-center gap-2 rounded-[4px] border border-hairline bg-paper-deep/50 px-3 py-2.5"
						>
							<span class="flex-1 truncate text-xs text-ink/60">Escrever para #geral…</span>
							<Paperclip class="size-3.5 text-ink/35" aria-hidden="true" />
							<Send class="size-3.5 text-flora" aria-hidden="true" />
						</div>
					</div>

					<!-- Tarefas -->
					<div
						role="tabpanel"
						id="panel-tarefas"
						aria-labelledby="tab-tarefas"
						hidden={active !== 'tarefas'}
						tabindex={0}
						class="min-h-[320px] p-2 focus-visible:ring-2 focus-visible:ring-flora focus-visible:outline-none focus-visible:ring-inset sm:p-3"
					>
						<div class="mb-3 flex items-center justify-between gap-3 px-1">
							<span class="font-mono text-[9px] tracking-[0.16em] text-ink/60 uppercase"
								>kanban · rbac</span
							>
							<span class="font-mono text-[9px] text-ink/60">Fase 0</span>
						</div>
						<div class="grid gap-2 sm:grid-cols-3">
							{#each kanban as column (column.title)}
								<div class="rounded-[4px] border border-hairline bg-paper-deep/50 p-2">
									<div class="flex items-center justify-between gap-2 px-0.5">
										<span class="flex items-center gap-1.5 text-[10px] font-semibold text-ink">
											<span class="size-1.5 rounded-full {column.dot}" aria-hidden="true"></span>
											{column.title}
										</span>
										<span class="font-mono text-[9px] text-ink/60">{column.cards.length}</span>
									</div>
									<div class="mt-2 space-y-1.5">
										{#each column.cards as card (card.title)}
											<div
												class="rounded-[4px] border border-hairline bg-paper px-2 py-2 transition-colors duration-200 hover:border-ink/25"
											>
												<p class="text-[11px]/[1.4] font-medium text-ink">{card.title}</p>
												<p
													class="mt-1 font-mono text-[9px] tracking-[0.08em] text-ink/60 uppercase"
												>
													{card.owner}
												</p>
											</div>
										{/each}
									</div>
								</div>
							{/each}
						</div>
					</div>

					<!-- Arquivos -->
					<div
						role="tabpanel"
						id="panel-arquivos"
						aria-labelledby="tab-arquivos"
						hidden={active !== 'arquivos'}
						tabindex={0}
						class="min-h-[320px] p-2 focus-visible:ring-2 focus-visible:ring-flora focus-visible:outline-none focus-visible:ring-inset sm:p-3"
					>
						<div class="mb-2 flex items-center justify-between gap-3 px-1">
							<span class="font-mono text-[9px] tracking-[0.16em] text-ink/60 uppercase"
								>arquivos · /acme</span
							>
							<span
								class="rounded-full border border-hairline bg-paper-deep px-2.5 py-1 font-mono text-[9px] tracking-[0.14em] text-ink/65 uppercase"
							>
								streaming local
							</span>
						</div>
						<ul class="border-t border-hairline">
							{#each files as file (file.name)}
								<li
									class="flex items-center gap-3 border-b border-hairline px-2 py-3 transition-colors duration-200 last:border-b-0 hover:bg-paper-deep/60"
								>
									<FileText class="size-4 shrink-0 text-flora" aria-hidden="true" />
									<div class="min-w-0 flex-1">
										<p class="truncate text-xs font-medium text-ink">{file.name}</p>
										<p class="mt-0.5 font-mono text-[9px] text-ink/60">
											{file.size} · {file.date}
										</p>
									</div>
									<span
										class="inline-flex shrink-0 items-center gap-1 rounded-full border border-flora/25 bg-sprout-soft px-2 py-0.5 font-mono text-[9px] tracking-[0.06em] text-forest"
									>
										<CircleCheck class="size-3" aria-hidden="true" />
										sha-256
									</span>
								</li>
							{/each}
						</ul>
					</div>

					<!-- Busca -->
					<div
						role="tabpanel"
						id="panel-busca"
						aria-labelledby="tab-busca"
						hidden={active !== 'busca'}
						tabindex={0}
						class="min-h-[320px] p-2 focus-visible:ring-2 focus-visible:ring-flora focus-visible:outline-none focus-visible:ring-inset sm:p-3"
					>
						<div class="mb-2 flex items-center justify-between gap-3 px-1">
							<span class="font-mono text-[9px] tracking-[0.16em] text-ink/60 uppercase"
								>busca · full-text</span
							>
							<span class="font-mono text-[9px] text-ink/60">⌘K</span>
						</div>
						<div
							class="flex items-center gap-2 rounded-[4px] border border-hairline bg-paper-deep/50 px-3 py-2.5 focus-within:border-flora/50"
						>
							<Search class="size-4 shrink-0 text-ink/60" aria-hidden="true" />
							<span class="flex-1 text-xs text-ink">fase 0</span>
							<span
								class="rounded-[3px] border border-hairline bg-paper px-1.5 py-0.5 font-mono text-[9px] text-ink/60"
								>⏎</span
							>
						</div>
						<ul class="mt-2 space-y-0.5">
							{#each results as result (result.title)}
								<li>
									<div
										class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 rounded-[4px] px-2 py-2.5 hover:bg-paper-deep/60 sm:flex-nowrap"
									>
										<div class="min-w-0">
											<p class="truncate text-xs font-medium text-ink">
												{#if result.accent}
													{result.title.split(result.accent)[0]}<mark
														class="rounded-[2px] bg-sprout-soft px-0.5 text-forest"
														>{result.accent}</mark
													>{result.title.split(result.accent)[1]}
												{:else}
													{result.title}
												{/if}
											</p>
											<p
												class="mt-0.5 flex flex-wrap items-center gap-1 font-mono text-[9px] text-ink/60"
											>
												{#each result.crumbs as crumb, index (crumb)}
													{#if index > 0}
														<ChevronRight class="size-2.5" aria-hidden="true" />
													{/if}
													<span>{crumb}</span>
												{/each}
											</p>
										</div>
										<span
											class="inline-flex shrink-0 items-center gap-1 rounded-full border border-hairline bg-paper-deep px-2 py-0.5 font-mono text-[9px] tracking-[0.04em] text-ink/65"
										>
											source: postgres
										</span>
									</div>
								</li>
							{/each}
						</ul>
					</div>
				</div>
			</div>
		</Reveal>
	</div>
</section>
