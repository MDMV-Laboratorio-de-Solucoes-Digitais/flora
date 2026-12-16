<script lang="ts">
	import { ApiClient } from '$lib/api/client';
	import { logger } from '$lib/utils/logger';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { apiErrorMessage, format, t } from '$lib/i18n';
	import { slugify } from '$lib/utils/slug';

	let name = $state('');
	let slug = $state('');
	let isSlugEdited = $state(false);
	let isSubmitting = $state(false);
	let successMessage = $state('');
	let errorMessage = $state('');

	const canSubmit = $derived(!isSubmitting && name.trim().length > 0 && slug.trim().length > 0);

	function onNameInput(event: Event) {
		name = (event.currentTarget as HTMLInputElement).value;
		if (!isSlugEdited) slug = slugify(name);
	}

	async function createOrganization() {
		const trimmedName = name.trim();
		const trimmedSlug = slug.trim();
		if (!trimmedName || !trimmedSlug || isSubmitting) return;
		isSubmitting = true;
		successMessage = '';
		errorMessage = '';
		try {
			// Same contract as the canonical select-org flow: the endpoint
			// requires both name and slug (CreateOrgRequest).
			await ApiClient.request('/api/v1/organizations', {
				method: 'POST',
				body: JSON.stringify({ name: trimmedName, slug: trimmedSlug })
			});
			successMessage = format('org.created', { name: trimmedName });
			name = '';
			slug = '';
			isSlugEdited = false;
		} catch (error) {
			logger.error('organization', 'Failed to create organization', undefined, error as Error);
			errorMessage = apiErrorMessage(error, 'error.createOrganization');
		} finally {
			isSubmitting = false;
		}
	}
</script>

<div class="space-y-4 rounded-lg border p-6 shadow-sm">
	<div class="space-y-2">
		<h2 class="text-2xl font-bold tracking-tight">{t['org.managerTitle']}</h2>
		<p class="text-sm text-muted-foreground">{t['org.managerDescription']}</p>
	</div>

	{#if successMessage}
		<div role="status" class="text-sm text-green-600">{successMessage}</div>
	{/if}
	{#if errorMessage}
		<div role="alert" class="text-sm text-destructive">{errorMessage}</div>
	{/if}

	<div class="space-y-2">
		<Label for="org-name">{t['org.managerName']}</Label>
		<Input
			id="org-name"
			value={name}
			oninput={onNameInput}
			placeholder={t['common.organizationPlaceholder']}
		/>
	</div>
	<div class="space-y-2">
		<Label for="org-slug">{t['org.slug']}</Label>
		<Input
			id="org-slug"
			value={slug}
			oninput={(event) => {
				slug = (event.currentTarget as HTMLInputElement).value;
				isSlugEdited = true;
			}}
			placeholder="empresa-exemplo"
		/>
	</div>

	<Button disabled={!canSubmit} onclick={createOrganization}>{t['org.create']}</Button>
</div>
