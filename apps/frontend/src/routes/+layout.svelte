<script lang="ts">
	import './layout.css';
	import { onMount } from 'svelte';
	import favicon from '$lib/assets/favicon.svg';
	import { authState } from '$lib/state/AuthState.svelte';
	import { themeStore } from '$lib/state/ThemeStore.svelte';
	import { t } from '$lib/i18n';

	let { children } = $props();

	// Cycle 188: resolve the theme (and follow OS changes while the setting is
	// `system`) from the first mount, whichever route the user lands on.
	onMount(() => {
		themeStore.syncFromEnvironment();
	});

	$effect(() => {
		if (authState.isInvalidated) {
			// Redirect to login flow
			location.assign('/login');
		}
	});
</script>

<svelte:head><link rel="icon" href={favicon} /></svelte:head>

{#if authState.isInvalidated}
	<div class="session-lock-overlay">
		<div class="session-lock-modal">
			<h2>{t['session.accessRevoked']}</h2>
			<p>{t['session.removed']}</p>
		</div>
	</div>
{:else if authState.isSessionLocked}
	<div class="session-lock-overlay">
		<div class="session-lock-modal">
			<h2>{t['session.expired']}</h2>
			<p>
				{t['session.readOnlyNotice']}
			</p>
			<button onclick={() => authState.logout()}>{t['session.logoutNow']}</button>
		</div>
	</div>
{/if}

<div class={authState.isSessionLocked ? 'read-only-mode' : ''}>
	{@render children()}
</div>

<style>
	.session-lock-overlay {
		position: fixed;
		top: 0;
		left: 0;
		width: 100vw;
		height: 100vh;
		background: rgba(0, 0, 0, 0.5);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 9999;
		pointer-events: none; /* Let clicks pass through to the background if we want true read-only, 
		                         but actually the spec says "UI overlay behavior". 
								 If it's an overlay that blocks, we shouldn't have pointer-events: none. 
								 Let's make it block interactions. */
	}

	.session-lock-overlay {
		pointer-events: auto;
	}

	.session-lock-modal {
		background: white;
		padding: 2rem;
		border-radius: 8px;
		text-align: center;
		color: black;
		pointer-events: auto;
	}

	.read-only-mode {
		opacity: 0.8;
		pointer-events: none; /* Disable all interactions with the app */
	}
</style>
