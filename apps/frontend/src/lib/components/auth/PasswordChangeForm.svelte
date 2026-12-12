<script lang="ts">
	import { goto } from '$app/navigation';
	import { API_BASE_URL } from '$lib/api/client';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { authState } from '$lib/state/AuthState.svelte';
	import { backendErrorMessage, t, type BackendErrorBody } from '$lib/i18n';
	import { isValidFloraPassword } from '$lib/utils/passwordGenerator';

	const { onsuccess }: { onsuccess: (revokedSessions: number) => void } = $props();

	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let errorMessage = $state<string | null>(null);
	let errorField = $state<'currentPassword' | 'newPassword' | 'confirmPassword' | null>(null);
	let isSubmitting = $state(false);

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
					const body = await readError(response);
					if (body.error === 'invalid_credentials') {
						fail(t['error.changePasswordCurrentWrong'], 'currentPassword');
					} else {
						// Sessão inválida/expirada/revogada: a rejeição do extractor
						// é texto puro, sem código de credencial (spec 195).
						authState.logout();
						await goto('/login?error=session_expired');
					}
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
			let revokedSessions = 0;
			try {
				const body: unknown = await response.json();
				if (body && typeof body === 'object') {
					const count = (body as { revoked_sessions?: unknown }).revoked_sessions;
					if (typeof count === 'number' && Number.isFinite(count) && count > 0) {
						revokedSessions = count;
					}
				}
			} catch {
				// Corpo ausente/ilegível: sem aviso (comportamento anterior).
			}
			currentPassword = '';
			newPassword = '';
			confirmPassword = '';
			onsuccess(revokedSessions);
		} catch (error_) {
			globalThis.console?.error('Falha ao trocar a senha', error_);
			fail(t['error.serverUnavailable'], null);
		} finally {
			isSubmitting = false;
		}
	}
</script>

<form
	novalidate
	onsubmit={(event) => {
		event.preventDefault();
		void handleSubmit();
	}}
>
	<div class="grid gap-4">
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
	</div>
	<div class="pt-4">
		<Button type="submit" class="w-full" disabled={isSubmitting}
			>{t['auth.changePassword.submit']}</Button
		>
	</div>
</form>
{#if errorMessage}
	<p role="alert" class="pt-2 text-center text-sm text-destructive">{errorMessage}</p>
{/if}
