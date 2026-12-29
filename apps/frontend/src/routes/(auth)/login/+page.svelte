<script lang="ts">
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import { ArrowLeft } from '@lucide/svelte';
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
	import { isSetupAvailable } from '$lib/setup/discovery';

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
			if (await isSetupAvailable(API_BASE_URL)) {
				await goto('/setup', { replaceState: true });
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
		{#if errorMessage}
			<p role="alert" class="px-6 pb-2 text-center text-sm text-destructive">{errorMessage}</p>
		{/if}
	</Card>
</div>
