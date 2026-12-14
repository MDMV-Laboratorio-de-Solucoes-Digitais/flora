<script lang="ts">
	import { page } from '$app/state';
	import { Menu, X } from '@lucide/svelte';

	import { loginHref } from '$lib/hostRouting';

	import FloraMark from './FloraMark.svelte';

	const loginUrl = $derived(loginHref(page.url.hostname));

	const links = [
		{ label: 'Na prática', href: '#produto' },
		{ label: 'Benefícios', href: '#recursos' },
		{ label: 'Controle', href: '#arquitetura' },
		{ label: 'Crescer', href: '#escala' },
		{ label: 'Serviço', href: '#licenca' }
	] as const;

	const focusRing =
		'focus-visible:ring-2 focus-visible:ring-flora focus-visible:ring-offset-2 focus-visible:ring-offset-paper focus-visible:outline-none';

	const linkClass = `text-[11px] font-mono tracking-[0.18em] uppercase text-ink/70 transition-colors duration-200 hover:text-flora rounded-[2px] ${focusRing}`;

	const ghostClass = `inline-flex items-center justify-center rounded-[4px] border border-hairline px-4 text-[13px] font-semibold text-ink transition-colors duration-200 hover:border-ink/30 hover:bg-paper-deep ${focusRing}`;

	const primaryClass = `inline-flex items-center justify-center rounded-[4px] bg-flora px-4 text-[13px] font-semibold text-paper transition-colors duration-200 hover:bg-forest ${focusRing}`;

	let isOpen = $state(false);
	let menuButton = $state<HTMLButtonElement | null>(null);

	function close() {
		isOpen = false;
	}

	function onKeydown(event: KeyboardEvent) {
		if (!isOpen || event.key !== 'Escape') return;
		close();
		menuButton?.focus();
	}
</script>

<svelte:window onkeydown={onKeydown} />

<header class="sticky top-0 z-50 border-b border-hairline bg-paper/85 backdrop-blur">
	<div
		class="mx-auto flex h-16 w-full max-w-[1200px] items-center justify-between gap-6 px-5 sm:px-8"
	>
		<a
			href="/"
			aria-label="Flora Workspace — página inicial"
			class="inline-flex rounded-[4px] {focusRing}"
		>
			<FloraMark size={26} />
		</a>

		<nav aria-label="Navegação principal" class="hidden items-center gap-8 lg:flex">
			{#each links as link (link.href)}
				<a href={link.href} class={linkClass}>{link.label}</a>
			{/each}
		</nav>

		<div class="hidden items-center gap-2 lg:flex">
			<a href={loginUrl} class="{ghostClass} h-9">Entrar</a>
			<a
				href="https://mdmv.com.br/#contato"
				target="_blank"
				rel="noopener noreferrer"
				class="{primaryClass} h-9"
			>
				Falar com a MDMV
				<span class="sr-only">(abre em nova aba)</span>
			</a>
		</div>

		<button
			bind:this={menuButton}
			type="button"
			aria-label={isOpen ? 'Fechar menu' : 'Abrir menu'}
			aria-expanded={isOpen}
			aria-controls="menu-mobile"
			onclick={() => (isOpen = !isOpen)}
			class="inline-grid size-10 place-items-center rounded-[4px] border border-hairline text-ink transition-colors duration-200 hover:border-ink/30 hover:bg-paper-deep lg:hidden {focusRing}"
		>
			{#if isOpen}
				<X class="size-5" aria-hidden="true" />
			{:else}
				<Menu class="size-5" aria-hidden="true" />
			{/if}
		</button>
	</div>

	{#if isOpen}
		<div
			id="menu-mobile"
			class="menu-panel absolute inset-x-0 top-full max-h-[calc(100dvh-4rem)] overflow-y-auto border-b border-hairline bg-paper lg:hidden"
		>
			<nav
				aria-label="Navegação principal"
				class="mx-auto w-full max-w-[1200px] px-5 pt-1 pb-6 sm:px-8"
			>
				<ul class="divide-y divide-hairline">
					{#each links as link (link.href)}
						<li>
							<a
								href={link.href}
								onclick={close}
								class="block py-3.5 font-mono text-[11px] tracking-[0.18em] text-ink/75 uppercase transition-colors duration-200 hover:text-flora {focusRing}"
							>
								{link.label}
							</a>
						</li>
					{/each}
				</ul>

				<div class="mt-5 grid grid-cols-2 gap-2.5">
					<a href={loginUrl} onclick={close} class="{ghostClass} h-10">Entrar</a>
					<a
						href="https://mdmv.com.br/#contato"
						target="_blank"
						rel="noopener noreferrer"
						onclick={close}
						class="{primaryClass} h-10"
					>
						Falar com a MDMV
						<span class="sr-only">(abre em nova aba)</span>
					</a>
				</div>
			</nav>
		</div>
	{/if}
</header>

<style>
	.menu-panel {
		animation: nav-panel-in 140ms ease-out;
	}

	@keyframes nav-panel-in {
		from {
			opacity: 0;
			transform: translateY(-4px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.menu-panel {
			animation: none;
		}
	}
</style>
