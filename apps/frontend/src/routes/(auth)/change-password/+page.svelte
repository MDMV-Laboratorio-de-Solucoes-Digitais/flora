<script lang="ts">
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import { API_BASE_URL } from '$lib/api/client';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import {
		Card,
		CardHeader,
		CardTitle,
		CardDescription,
		CardContent,
		CardFooter
	} from '$lib/components/ui/card';
	import { Label } from '$lib/components/ui/label';
	import { authState } from '$lib/state/AuthState.svelte';
	import { backendErrorMessage, t, type BackendErrorBody } from '$lib/i18n';
	import { isValidFloraPassword } from '$lib/utils/passwordGenerator';

	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let errorMessage = $state<string | null>(null);
	let errorField = $state<'currentPassword' | 'newPassword' | 'confirmPassword' | null>(null);
	let isSubmitting = $state(false);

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

	function fail(message: string, field: typeof errorField) {
		errorMessage = message;
		errorField = field;
		if (field) (document.querySelector(`#${field}`) as HTMLElement | null)?.focus();
	}

	async function readError(response: Response): Promise<BackendErrorBody> {
		try {
			const body: unknown = await response.json();
			return body && typeof body === 'object' ? (body as BackendErrorBody) : {};
		} catch {
			return {};
		}
	}

	async function handleSubmit() {
		if (isSubmitting) return;
		errorMessage = null;
		errorField = null;
		if (!isValidFloraPassword(newPassword)) {
			fail(t['error.changePasswordPolicy'], 'newPassword');
			return;
		}
		if (newPassword === currentPassword) {
			fail(t['error.changePasswordSameAsCurrent'], 'newPassword');
			return;
		}
		if (newPassword !== confirmPassword) {
			fail(t['error.changePasswordMismatch'], 'confirmPassword');
			return;
		}
		isSubmitting = true;
		try {
			// Fetch direto (não ApiClient): aqui um 401 significa "senha atual
			// errada", não sessão inválida — ApiClient travaria a sessão.
			const response = await fetch(`${API_BASE_URL}/api/v1/auth/change-password`, {
				method: 'POST',
				headers: {
					'Content-Type': 'application/json',
					Authorization: `Bearer ${authState.token}`
				},
				body: JSON.stringify({ current_password: currentPassword, new_password: newPassword })
			});
			if (!response.ok) {
				if (response.status === 401) {
					fail(t['error.changePasswordCurrentWrong'], 'currentPassword');
				} else if (response.status === 422) {
					fail(t['error.changePasswordPolicy'], 'newPassword');
				} else {
					fail(
						backendErrorMessage(
							await readError(response),
							response.status,
							'error.changePasswordFailed'
						),
						null
					);
				}
				return;
			}
			authState.clearPendingPasswordChange();
			await goto(normalDestination());
		} catch (error_) {
			globalThis.console?.error('Falha ao trocar a senha', error_);
			fail(t['error.serverUnavailable'], null);
		} finally {
			isSubmitting = false;
		}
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
		<form
			novalidate
			onsubmit={(event) => {
				event.preventDefault();
				void handleSubmit();
			}}
		>
			<CardContent class="grid gap-4">
				<div class="grid gap-2">
					<Label for="currentPassword">{t['auth.changePassword.currentPassword']}</Label>
					<Input
						id="currentPassword"
						name="current_password"
						type="password"
						bind:value={currentPassword}
						autocomplete="current-password"
						required={true}
						placeholder={t['auth.changePassword.currentPassword']}
						aria-invalid={errorField === 'currentPassword' ? true : undefined}
					/>
				</div>
				<div class="grid gap-2">
					<Label for="newPassword">{t['auth.changePassword.newPassword']}</Label>
					<Input
						id="newPassword"
						name="new_password"
						type="password"
						bind:value={newPassword}
						autocomplete="new-password"
						required={true}
						placeholder={t['auth.changePassword.newPasswordPlaceholder']}
						aria-invalid={errorField === 'newPassword' ? true : undefined}
					/>
				</div>
				<div class="grid gap-2">
					<Label for="confirmPassword">{t['auth.changePassword.confirmPassword']}</Label>
					<Input
						id="confirmPassword"
						name="confirm_password"
						type="password"
						bind:value={confirmPassword}
						autocomplete="new-password"
						required={true}
						placeholder={t['auth.changePassword.confirmPasswordPlaceholder']}
						aria-invalid={errorField === 'confirmPassword' ? true : undefined}
					/>
				</div>
			</CardContent>
			<CardFooter class="flex flex-col gap-2 pt-4">
				<Button type="submit" class="w-full" disabled={isSubmitting}
					>{t['auth.changePassword.submit']}</Button
				>
			</CardFooter>
		</form>
		{#if errorMessage}
			<p role="alert" class="px-6 pb-2 text-center text-sm text-destructive">{errorMessage}</p>
		{/if}
	</Card>
</div>
