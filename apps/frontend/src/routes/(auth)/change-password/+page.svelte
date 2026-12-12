<script lang="ts">
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import PasswordChangeForm from '$lib/components/auth/PasswordChangeForm.svelte';
	import {
		Card,
		CardHeader,
		CardTitle,
		CardDescription,
		CardContent
	} from '$lib/components/ui/card';
	import { authState } from '$lib/state/AuthState.svelte';
	import { t } from '$lib/i18n';

	function normalDestination(): string {
		return authState.organizationId ? '/tasks' : '/select-org';
	}

	onMount(() => {
		if (!authState.isAuthenticated || !authState.token) {
			void goto('/login');
			return;
		}
		if (!authState.hasPendingPasswordChange) {
			void goto(normalDestination());
		}
	});

	async function handleSuccess() {
		authState.clearPendingPasswordChange();
		await goto(normalDestination());
	}
</script>

<svelte:head><title>{t['auth.changePassword.title']} · Flora</title></svelte:head>

<div class="flex min-h-screen flex-col items-center justify-center gap-4 bg-muted/40 p-4">
	<Card class="w-full max-w-md shadow-lg">
		<CardHeader class="space-y-1 text-center">
			<CardTitle class="text-2xl font-bold tracking-tight"
				>{t['auth.changePassword.title']}</CardTitle
			>
			<CardDescription>{t['auth.changePassword.description']}</CardDescription>
		</CardHeader>
		<CardContent>
			<PasswordChangeForm onsuccess={handleSuccess} />
		</CardContent>
	</Card>
</div>
