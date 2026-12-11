<script lang="ts">
	import PasswordChangeForm from '$lib/components/auth/PasswordChangeForm.svelte';
	import { authState } from '$lib/state/AuthState.svelte';
	import { t } from '$lib/i18n';

	let hasChanged = $state(false);

	function handleSuccess() {
		hasChanged = true;
	}
</script>

{#if authState.authMethod === 'password'}
	<section
		class="space-y-4 rounded-lg border p-6 shadow-sm"
		aria-labelledby="settings-password-title"
	>
		<div class="space-y-2">
			<h2 id="settings-password-title" class="text-2xl font-bold tracking-tight">
				{t['settings.password.title']}
			</h2>
			<p class="text-sm text-muted-foreground">{t['settings.password.description']}</p>
		</div>

		<PasswordChangeForm onsuccess={handleSuccess} />
		{#if hasChanged}
			<div role="status" class="text-sm text-green-700 dark:text-green-400">
				{t['settings.passwordChanged']}
			</div>
		{/if}
	</section>
{/if}
