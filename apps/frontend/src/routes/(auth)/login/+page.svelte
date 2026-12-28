<script lang="ts">
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import { ArrowLeft } from '@lucide/svelte';
	import { API_BASE_URL } from '$lib/api/client';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import PasswordGeneratorField from '$lib/components/auth/PasswordGeneratorField.svelte';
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
	import {
		canSubmitGeneratedBootstrapPassword,
		isValidFloraPassword
	} from '$lib/utils/passwordGenerator';

	let canBootstrap = $state(false);
	let workspaceName = $state('Flora');
	let adminEmail = $state('admin@flora.local');
	let adminPassword = $state('');
	let hasGeneratedBootstrapPassword = $state(false);
	let hasCopiedBootstrapPassword = $state(false);
	let hasConfirmedBootstrapSave = $state(false);
	let email = $state('');
	let password = $state('');
	let errorMessage = $state<string | null>(null);
	let isSubmitting = $state(false);

	onMount(() => {
		const errorCode = new URLSearchParams(location.search).get('error');
		if (errorCode) {
			errorMessage =
				errorCode === 'session_expired' ? t['error.sessionExpired'] : t['error.ssoFailed'];
		}
		void (async () => {
			try {
				const response = await fetch(`${API_BASE_URL}/api/v1/bootstrap/status`);
				if (!response.ok) {
					canBootstrap = false;
					return;
				}
				const data: unknown = await response.json();
				canBootstrap =
					typeof data === 'object' &&
					data !== null &&
					(data as { available?: unknown }).available === true;
			} catch (error_) {
				globalThis.console?.error('Falha ao consultar status da instalação', error_);
				canBootstrap = false;
			}
		})();
	});

	async function readError(response: Response): Promise<BackendErrorBody> {
		try {
			const body: unknown = await response.json();
			return body && typeof body === 'object' ? (body as BackendErrorBody) : {};
		} catch {
			return {};
		}
	}

	async function handleLogin() {
		if (isSubmitting) return;
		isSubmitting = true;
		errorMessage = null;
		try {
			const response = await fetch(`${API_BASE_URL}/api/v1/auth/password/login`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ email, password })
			});
			if (!response.ok) {
				errorMessage = backendErrorMessage(
					await readError(response),
					response.status,
					'error.loginFailed'
				);
				return;
			}
			const data = await response.json();
			const requiresPasswordChange = data.must_change_password === true;
			authState.login(
				String(data.session_token),
				{ id: data.user_id },
				data.organization_id ?? null,
				requiresPasswordChange,
				'password'
			);
			let destination =
				data.next_step === 'select_or_create_organization' ? '/select-org' : '/tasks';
			if (requiresPasswordChange) destination = '/change-password';
			await goto(destination);
		} catch (error_) {
			globalThis.console?.error('Falha ao entrar', error_);
			errorMessage = t['error.serverUnavailable'];
		} finally {
			isSubmitting = false;
		}
	}

	async function handleSso() {
		if (isSubmitting) return;
		isSubmitting = true;
		errorMessage = null;
		try {
			const redirectUri = `${location.origin}/callback`;
			const response = await fetch(
				`${API_BASE_URL}/api/v1/auth/login?redirect_uri=${encodeURIComponent(redirectUri)}`,
				{ credentials: 'include' }
			);
			if (!response.ok) {
				const body = await readError(response);
				errorMessage = backendErrorMessage(body, response.status, 'error.ssoFailed');
				return;
			}
			const data = await response.json();
			if (!data.authorization_url) {
				errorMessage = t['error.oidcNoAuthorizationUrl'];
				return;
			}
			if (typeof sessionStorage !== 'undefined' && data.state) {
				sessionStorage.setItem('flora.oauth.state', String(data.state));
				sessionStorage.setItem('flora.oauth.redirect_uri', redirectUri);
			}
			location.assign(String(data.authorization_url));
		} catch (error_) {
			globalThis.console?.error('Falha ao iniciar SSO', error_);
			errorMessage = t['error.serverUnavailable'];
		} finally {
			isSubmitting = false;
		}
	}

	async function handleBootstrap() {
		if (isSubmitting) return;
		if (!workspaceName.trim()) {
			errorMessage = t['error.organizationNameValidation'];
			return;
		}
		if (!adminEmail.trim() || !adminEmail.includes('@')) {
			errorMessage = t['error.adminEmailValidation'];
			return;
		}
		if (!isValidFloraPassword(adminPassword)) {
			errorMessage = t['error.adminPasswordValidation'];
			return;
		}
		if (
			!canSubmitGeneratedBootstrapPassword({
				isGenerated: hasGeneratedBootstrapPassword,
				isCopied: hasCopiedBootstrapPassword,
				isConfirmedSaved: hasConfirmedBootstrapSave
			})
		) {
			errorMessage = t['bootstrap.confirmSavedRequired'];
			return;
		}
		isSubmitting = true;
		errorMessage = null;
		try {
			const response = await fetch(`${API_BASE_URL}/api/v1/bootstrap`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					organization_name: workspaceName,
					admin_email: adminEmail,
					admin_password: adminPassword
				})
			});
			if (!response.ok) {
				const body = await readError(response);
				if (response.status === 409) canBootstrap = false;
				errorMessage = backendErrorMessage(body, response.status, 'error.bootstrapFailed');
				return;
			}
			const data = await response.json();
			authState.login(
				String(data.session_token),
				{ id: data.user_id },
				data.organization_id ?? null,
				false,
				'password'
			);
			await goto('/tasks');
		} catch (error_) {
			globalThis.console?.error('Falha ao criar workspace', error_);
			errorMessage = t['error.serverUnavailable'];
		} finally {
			isSubmitting = false;
		}
	}

	function toggleSetup() {
		canBootstrap = !canBootstrap;
		errorMessage = null;
	}
</script>

<svelte:head><title>Entrar · Flora</title></svelte:head>

<div class="flex min-h-screen flex-col items-center justify-center gap-4 bg-muted/40 p-4">
	<a
		href="/"
		class="inline-flex w-full max-w-md items-center gap-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground"
	>
		<ArrowLeft class="size-4" />
		Voltar ao início
	</a>
	<Card class="w-full max-w-md shadow-lg">
		{#if canBootstrap}
			<CardHeader class="space-y-1 text-center">
				<CardTitle class="text-2xl font-bold tracking-tight">{t['auth.setup.title']}</CardTitle>
				<CardDescription>{t['auth.setup.description']}</CardDescription>
			</CardHeader>
			<form
				novalidate
				onsubmit={(event) => {
					event.preventDefault();
					void handleBootstrap();
				}}
			>
				<CardContent class="grid gap-4">
					<div class="grid gap-2">
						<Label for="workspaceName">{t['auth.setup.workspaceName']}</Label>
						<Input
							id="workspaceName"
							bind:value={workspaceName}
							autocomplete="organization"
							placeholder={t['auth.setup.workspacePlaceholder']}
						/>
					</div>
					<div class="grid gap-2">
						<Label for="adminEmail">{t['auth.setup.adminEmail']}</Label>
						<Input
							id="adminEmail"
							type="email"
							bind:value={adminEmail}
							autocomplete="username"
							placeholder={t['auth.setup.adminEmailPlaceholder']}
						/>
					</div>
					<PasswordGeneratorField
						id="adminPassword"
						label={t['auth.setup.adminPassword']}
						bind:value={adminPassword}
						minlength={15}
						required={true}
						placeholder={t['auth.setup.adminPasswordPlaceholder']}
						disabled={isSubmitting}
						mode="self"
						ongenerate={() => {
							hasGeneratedBootstrapPassword = true;
							hasCopiedBootstrapPassword = false;
							hasConfirmedBootstrapSave = false;
						}}
						oncopy={() => {
							hasCopiedBootstrapPassword = true;
						}}
						onmanualinput={() => {
							hasGeneratedBootstrapPassword = false;
							hasCopiedBootstrapPassword = false;
							hasConfirmedBootstrapSave = false;
						}}
					/>
					{#if hasGeneratedBootstrapPassword && !hasCopiedBootstrapPassword}
						<label
							for="bootstrap-confirm-saved"
							class="flex min-h-6 cursor-pointer items-center gap-2 text-xs text-muted-foreground"
						>
							<input
								id="bootstrap-confirm-saved"
								type="checkbox"
								bind:checked={hasConfirmedBootstrapSave}
								class="size-4 rounded border-input accent-primary"
							/>
							<span>{t['bootstrap.confirmSavedPassword']}</span>
						</label>
					{/if}
				</CardContent>
				<CardFooter class="flex flex-col gap-2 pt-4">
					<Button type="submit" class="w-full" disabled={isSubmitting}>
						{t['auth.setup.submit']}
					</Button>
					<Button type="button" variant="ghost" class="w-full" onclick={toggleSetup}>
						{t['auth.setup.backToLogin']}
					</Button>
				</CardFooter>
			</form>
		{:else}
			<!-- A real form so Enter in the e-mail/password fields submits (implicit
			     submission via the default submit button). `contents` keeps the
			     card's flex gap identical to the pre-form markup. -->
			<form
				novalidate
				class="contents"
				onsubmit={(event) => {
					event.preventDefault();
					void handleLogin();
				}}
			>
				<CardHeader class="space-y-1 text-center">
					<CardTitle class="text-2xl font-bold tracking-tight">{t['auth.login.title']}</CardTitle>
					<CardDescription>{t['auth.login.description']}</CardDescription>
				</CardHeader>
				<CardContent class="grid gap-4">
					<div class="grid gap-2">
						<Label for="loginEmail">{t['auth.login.email']}</Label>
						<Input
							id="loginEmail"
							type="email"
							bind:value={email}
							placeholder={t['auth.login.emailPlaceholder']}
						/>
					</div>
					<div class="grid gap-2">
						<Label for="loginPassword">{t['auth.login.password']}</Label>
						<Input
							id="loginPassword"
							type="password"
							bind:value={password}
							placeholder={t['auth.login.passwordPlaceholder']}
						/>
					</div>
				</CardContent>
				<CardFooter class="flex flex-col gap-2">
					<Button type="submit" class="w-full" disabled={isSubmitting}>
						{t['auth.login.submit']}
					</Button>
					<Button
						type="button"
						variant="outline"
						class="w-full"
						onclick={handleSso}
						disabled={isSubmitting}
					>
						{t['auth.login.sso']}
					</Button>
				</CardFooter>
			</form>
		{/if}
		{#if errorMessage}
			<p role="alert" class="px-6 pb-2 text-center text-sm text-destructive">{errorMessage}</p>
		{/if}
	</Card>
</div>
