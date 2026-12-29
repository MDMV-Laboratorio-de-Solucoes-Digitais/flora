<script lang="ts">
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import { API_BASE_URL } from '$lib/api/client';
	import Architecture from '$lib/components/landing/Architecture.svelte';
	import Features from '$lib/components/landing/Features.svelte';
	import FinalCta from '$lib/components/landing/FinalCta.svelte';
	import Hero from '$lib/components/landing/Hero.svelte';
	import OpenSource from '$lib/components/landing/OpenSource.svelte';
	import ProductPreview from '$lib/components/landing/ProductPreview.svelte';
	import SiteFooter from '$lib/components/landing/SiteFooter.svelte';
	import SiteNav from '$lib/components/landing/SiteNav.svelte';
	import Tiers from '$lib/components/landing/Tiers.svelte';
	import { rootRedirectTarget } from '$lib/hostRouting';
	import { isSetupAvailable } from '$lib/setup/discovery';

	// Navegação SPA para `/` (ex.: "Voltar ao início" do login) não passa pelo
	// hook do servidor — sem esta guarda a landing renderizaria no host interno.
	$effect(() => {
		const target = rootRedirectTarget(location.hostname, location.pathname);
		// replace (não assign): espelha o 302 do servidor e não deixa a entrada
		// `/` armadilhada no histórico contra o botão Voltar (ACR 225 r2).
		if (target !== null) location.replace(target);
	});

	// Primeira inicialização: numa instalação vazia a raiz leva ao wizard de
	// configuração (`/setup`) em vez da landing institucional.
	onMount(() => {
		void (async () => {
			if (await isSetupAvailable(API_BASE_URL)) {
				await goto('/setup');
			}
		})();
	});
</script>

<svelte:head>
	<title>Flora Workspace — código aberto para a sua empresa</title>
	<meta
		name="description"
		content="Conversas, tarefas, arquivos e busca em um só lugar, no seu servidor. Flora é código aberto e gratuito para auto-hospedar; a MDMV oferece instalação, configuração e manutenção para PMEs."
	/>
	<link rel="preconnect" href="https://fonts.googleapis.com" />
	<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="anonymous" />
	<link
		href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,200..800&family=Source+Sans+3:wght@300;400;500;600;700&display=swap"
		rel="stylesheet"
	/>
</svelte:head>

<div class="min-h-screen bg-paper font-body text-ink selection:bg-sprout-soft selection:text-ink">
	<a
		href="#conteudo"
		class="sr-only focus:not-sr-only focus:fixed focus:top-4 focus:left-4 focus:z-[100] focus:rounded-[4px] focus:bg-flora focus:px-4 focus:py-2 focus:text-sm focus:font-semibold focus:text-paper focus:outline-none"
	>
		Pular para o conteúdo
	</a>

	<SiteNav />

	<main id="conteudo" tabindex="-1">
		<Hero />
		<ProductPreview />
		<Features />
		<Architecture />
		<Tiers />
		<OpenSource />
		<FinalCta />
	</main>

	<SiteFooter />
</div>
