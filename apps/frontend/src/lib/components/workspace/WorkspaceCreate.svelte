<script lang="ts">
	import { ApiClient } from '$lib/api/client';
	import { logger } from '$lib/utils/logger';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { apiErrorMessage, format, t } from '$lib/i18n';

	let name = $state('');
	let isSubmitting = $state(false);
	let successMessage = $state('');
	let errorMessage = $state('');

	const canSubmit = $derived(!isSubmitting && name.trim().length > 0);

	async function createWorkspace() {
		const trimmedName = name.trim();
		if (!trimmedName || isSubmitting) return;
		isSubmitting = true;
		successMessage = '';
		errorMessage = '';
		try {
			await ApiClient.request('/api/v1/workspaces', {
				method: 'POST',
				body: JSON.stringify({ name: trimmedName })
			});
			successMessage = format('workspace.created', { name: trimmedName });
			name = '';
		} catch (error) {
			logger.error('workspace', 'Failed to create workspace', undefined, error as Error);
			errorMessage = apiErrorMessage(error, 'error.createWorkspace');
		} finally {
			isSubmitting = false;
		}
	}
</script>

<div class="space-y-4 rounded-lg border p-6 shadow-sm">
	<div class="space-y-2">
		<h2 class="text-2xl font-bold tracking-tight">{t['workspace.createTitle']}</h2>
		<p class="text-sm text-muted-foreground">{t['workspace.createDescription']}</p>
	</div>

	{#if successMessage}
		<div role="status" class="text-sm text-green-600">{successMessage}</div>
	{/if}
	{#if errorMessage}
		<div role="alert" class="text-sm text-destructive">{errorMessage}</div>
	{/if}

	<div class="space-y-2">
		<Label for="workspace-name">{t['workspace.name']}</Label>
		<Input
			id="workspace-name"
			bind:value={name}
			placeholder={t['common.organizationPlaceholder']}
		/>
	</div>
	<Button disabled={!canSubmit} onclick={createWorkspace}>{t['workspace.create']}</Button>
</div>
