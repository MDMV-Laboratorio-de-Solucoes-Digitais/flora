<script lang="ts">
	import { goto } from '$app/navigation';
	import { onMount, tick } from 'svelte';
	import {
		ArrowLeft,
		ArrowRight,
		CircleCheck,
		CircleMinus,
		Info,
		RefreshCw,
		TriangleExclamationPoint
	} from '@lucide/svelte';
	import { API_BASE_URL } from '$lib/api/client';
	import PasswordGeneratorField from '$lib/components/auth/PasswordGeneratorField.svelte';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import {
		Card,
		CardContent,
		CardDescription,
		CardFooter,
		CardHeader,
		CardTitle
	} from '$lib/components/ui/card';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import {
		backendErrorMessage,
		format,
		t,
		type BackendErrorBody,
		type TranslationKey
	} from '$lib/i18n';
	import {
		checkHintKey,
		checkStatusDetailKey,
		checkStatusLabelKey,
		checkTitleKey,
		environmentSnippet,
		fetchSetupDiscovery,
		isValidSetupEmail,
		suggestedOrganizationName,
		summarizeDiscovery,
		type SetupCheckStatus,
		type SetupDiscovery
	} from '$lib/setup/discovery';
	import { authState } from '$lib/state/AuthState.svelte';
	import {
		canSubmitGeneratedBootstrapPassword,
		isValidFloraPassword
	} from '$lib/utils/passwordGenerator';

	type Step = 1 | 2 | 3;
	type FieldId = 'organizationName' | 'adminEmail' | 'adminPassword';
	type SetupFormError = { field: FieldId | 'confirmSaved'; messageKey: TranslationKey };

	const TOTAL_STEPS = 3;

	const FIELD_INPUT_IDS: Record<FieldId, string> = {
		organizationName: 'setupOrganizationName',
		adminEmail: 'setupAdminEmail',
		adminPassword: 'setupAdminPassword'
	};

	const STEP_TITLE_KEYS: Record<Step, TranslationKey> = {
		1: 'setup.step1.title',
		2: 'setup.step2.title',
		3: 'setup.step3.title'
	};

	const STEP_DESCRIPTION_KEYS: Record<Step, TranslationKey> = {
		1: 'setup.step1.description',
		2: 'setup.step2.description',
		3: 'setup.step3.description'
	};

	const BADGE_VARIANTS: Record<SetupCheckStatus, 'secondary' | 'destructive' | 'outline'> = {
		ok: 'secondary',
		needs_attention: 'destructive',
		optional: 'outline',
		unavailable: 'outline'
	};

	let step = $state<Step>(1);
	let isDiscovering = $state(true);
	let discovery = $state<SetupDiscovery | null>(null);
	let isDiscoveryError = $state(false);
	let organizationName = $state('');
	let suggestion = $state('Flora');
	let isOrganizationTouched = $state(false);
	let adminEmail = $state('');
	let adminPassword = $state('');
	let hasGeneratedBootstrapPassword = $state(false);
	let hasCopiedBootstrapPassword = $state(false);
	let hasConfirmedBootstrapSave = $state(false);
	let errors = $state<SetupFormError[]>([]);
	let submitError = $state<string | null>(null);
	let hasConflict = $state(false);
	let isSubmitting = $state(false);

	let headingElement = $state<HTMLElement | null>(null);
	let errorSummaryElement = $state<HTMLElement | null>(null);
	let submitErrorElement = $state<HTMLElement | null>(null);

	const stepTitle = $derived(t[STEP_TITLE_KEYS[step]]);
	const stepDescription = $derived(t[STEP_DESCRIPTION_KEYS[step]]);
	const stepIndicator = $derived(
		format('setup.stepIndicator', { current: step, total: TOTAL_STEPS })
	);
	const summary = $derived(discovery ? summarizeDiscovery(discovery) : null);
	const announcement = $derived(
		summary
			? format('setup.detectionSummary', {
					ok: summary.ok,
					attention: summary.needsAttention,
					optional: summary.optional,
					unavailable: summary.unavailable
				})
			: ''
	);
	const checkRows = $derived(
		discovery
			? discovery.checks.map((check) => {
					const hintKey = checkHintKey(check.id);
					return {
						id: check.id,
						status: check.status,
						title: t[checkTitleKey(check.id)],
						statusLabel: t[checkStatusLabelKey(check.status)],
						detail: t[checkStatusDetailKey(check.status)],
						hint: hintKey ? t[hintKey] : null,
						current: check.current,
						suggested: check.suggested,
						snippet: environmentSnippet(check)
					};
				})
			: []
	);
	const isOrganizationEdited = $derived(organizationName.trim() !== suggestion);
	const organizationError = $derived(errorFor('organizationName'));
	const adminEmailError = $derived(errorFor('adminEmail'));
	const adminPasswordError = $derived(errorFor('adminPassword'));
	const confirmSavedError = $derived(errorFor('confirmSaved'));

	function errorFor(field: FieldId | 'confirmSaved'): string | null {
		const found = errors.find((entry) => entry.field === field);
		return found ? t[found.messageKey] : null;
	}

	async function focusHeading(): Promise<void> {
		await tick();
		headingElement?.focus();
	}

	async function focusErrorSummary(): Promise<void> {
		await tick();
		errorSummaryElement?.focus();
	}

	async function focusField(field: FieldId): Promise<void> {
		await tick();
		document.querySelector<HTMLElement>(`#${FIELD_INPUT_IDS[field]}`)?.focus();
	}

	async function loadDiscovery(): Promise<void> {
		isDiscovering = true;
		isDiscoveryError = false;
		const result = await fetchSetupDiscovery(API_BASE_URL);
		isDiscovering = false;
		if (result.kind === 'configured') {
			await goto('/login', { replaceState: true });
			return;
		}
		if (result.kind === 'error') {
			isDiscoveryError = true;
			discovery = null;
			return;
		}
		discovery = result.discovery;
		const nextSuggestion = suggestedOrganizationName(result.discovery);
		suggestion = nextSuggestion;
		if (!isOrganizationTouched) organizationName = nextSuggestion;
	}

	function areIdentityFieldsValid(): boolean {
		const next: SetupFormError[] = [];
		if (!organizationName.trim()) {
			next.push({ field: 'organizationName', messageKey: 'error.organizationNameValidation' });
		}
		if (!isValidSetupEmail(adminEmail)) {
			next.push({ field: 'adminEmail', messageKey: 'error.adminEmailValidation' });
		}
		if (!isValidFloraPassword(adminPassword)) {
			next.push({ field: 'adminPassword', messageKey: 'error.adminPasswordValidation' });
		}
		if (
			!canSubmitGeneratedBootstrapPassword({
				isGenerated: hasGeneratedBootstrapPassword,
				isCopied: hasCopiedBootstrapPassword,
				isConfirmedSaved: hasConfirmedBootstrapSave
			})
		) {
			next.push({ field: 'confirmSaved', messageKey: 'bootstrap.confirmSavedRequired' });
		}
		errors = next;
		return next.length === 0;
	}

	async function changeStep(next: Step): Promise<void> {
		errors = [];
		submitError = null;
		hasConflict = false;
		step = next;
		await focusHeading();
	}

	async function goToReview(): Promise<void> {
		if (!areIdentityFieldsValid()) {
			await focusErrorSummary();
			return;
		}
		await changeStep(3);
	}

	async function readError(response: Response): Promise<BackendErrorBody> {
		try {
			const body: unknown = await response.json();
			return body && typeof body === 'object' ? (body as BackendErrorBody) : {};
		} catch {
			return {};
		}
	}

	async function handleCreate(): Promise<void> {
		if (isSubmitting) return;
		if (!areIdentityFieldsValid()) {
			step = 2;
			await focusErrorSummary();
			return;
		}
		isSubmitting = true;
		submitError = null;
		hasConflict = false;
		try {
			const response = await fetch(`${API_BASE_URL}/api/v1/bootstrap`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					organization_name: organizationName.trim(),
					admin_email: adminEmail.trim(),
					admin_password: adminPassword
				})
			});
			if (!response.ok) {
				if (response.status === 409) {
					hasConflict = true;
					submitError = t['error.conflict'];
				} else {
					submitError = backendErrorMessage(
						await readError(response),
						response.status,
						'error.bootstrapFailed'
					);
				}
				await tick();
				submitErrorElement?.focus();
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
			submitError = t['error.serverUnavailable'];
			await tick();
			submitErrorElement?.focus();
		} finally {
			isSubmitting = false;
		}
	}

	onMount(() => {
		void loadDiscovery();
	});
</script>

<svelte:head><title>{stepTitle} · Flora</title></svelte:head>

<div class="flex min-h-screen flex-col items-center justify-center gap-4 bg-muted/40 p-4">
	<div class="w-full max-w-2xl">
		{#if isDiscovering}
			<Card class="shadow-lg">
				<CardHeader class="space-y-1">
					<CardTitle class="text-2xl font-bold tracking-tight">{t['setup.title']}</CardTitle>
					<CardDescription>{t['setup.subtitle']}</CardDescription>
				</CardHeader>
				<CardContent>
					<p role="status" class="flex items-center gap-2 text-sm text-muted-foreground">
						<RefreshCw class="size-4 animate-spin" aria-hidden="true" />
						{t['setup.loading']}
					</p>
				</CardContent>
			</Card>
		{:else if isDiscoveryError}
			<Card class="shadow-lg">
				<CardHeader class="space-y-1">
					<CardTitle class="text-2xl font-bold tracking-tight">{t['setup.title']}</CardTitle>
					<CardDescription>{t['setup.subtitle']}</CardDescription>
				</CardHeader>
				<CardContent class="grid gap-2">
					<p role="alert" class="text-sm text-destructive">{t['setup.loadError']}</p>
					<p class="text-sm text-muted-foreground">{t['setup.loadErrorHint']}</p>
				</CardContent>
				<CardFooter class="flex flex-col gap-2 sm:flex-row">
					<Button type="button" onclick={() => void loadDiscovery()}>
						<RefreshCw class="size-4" aria-hidden="true" />
						{t['setup.retry']}
					</Button>
					<Button type="button" variant="outline" onclick={() => void goto('/login')}>
						{t['setup.goToLogin']}
					</Button>
				</CardFooter>
			</Card>
		{:else if discovery}
			<Card class="shadow-lg">
				<CardHeader class="space-y-1">
					<p class="text-xs font-medium tracking-wide text-muted-foreground uppercase">
						{stepIndicator}
					</p>
					<h1
						bind:this={headingElement}
						tabindex="-1"
						class="text-2xl font-bold tracking-tight outline-none"
					>
						{stepTitle}
					</h1>
					<CardDescription>{stepDescription}</CardDescription>
				</CardHeader>
				<p class="sr-only" role="status" aria-live="polite">{announcement}</p>

				{#if step === 1}
					<CardContent class="grid gap-4">
						{#if discovery.detected.request_origin}
							<p class="text-sm text-muted-foreground">
								{format('setup.domainDetected', {
									origin: discovery.detected.request_origin
								})}
							</p>
						{/if}
						<ul class="grid gap-3">
							{#each checkRows as row (row.id)}
								<li
									class="rounded-lg border border-border p-3"
									data-testid={`setup-check-${row.id}`}
									data-status={row.status}
								>
									<div class="flex flex-wrap items-center justify-between gap-2">
										<h2 class="text-sm font-semibold">{row.title}</h2>
										<Badge variant={BADGE_VARIANTS[row.status]}>
											{#if row.status === 'ok'}
												<CircleCheck class="size-3" aria-hidden="true" />
											{:else if row.status === 'needs_attention'}
												<TriangleExclamationPoint class="size-3" aria-hidden="true" />
											{:else if row.status === 'optional'}
												<Info class="size-3" aria-hidden="true" />
											{:else}
												<CircleMinus class="size-3" aria-hidden="true" />
											{/if}
											{row.statusLabel}
										</Badge>
									</div>
									<p class="mt-1 text-sm text-muted-foreground">{row.detail}</p>
									{#if row.hint}
										<p class="mt-1 text-xs text-muted-foreground">{row.hint}</p>
									{/if}
									{#if row.current || row.suggested}
										<dl class="mt-2 grid gap-1 text-xs">
											{#if row.current}
												<div class="flex flex-wrap gap-1">
													<dt class="text-muted-foreground">{t['setup.current']}:</dt>
													<dd><code>{row.current}</code></dd>
												</div>
											{/if}
											{#if row.suggested}
												<div class="flex flex-wrap gap-1">
													<dt class="text-muted-foreground">{t['setup.suggested']}:</dt>
													<dd><code>{row.suggested}</code></dd>
												</div>
											{/if}
										</dl>
									{/if}
									{#if row.snippet}
										<div class="mt-2 grid gap-1">
											<p class="text-xs font-medium">{t['setup.snippetLabel']}</p>
											<pre
												class="overflow-x-auto rounded-md bg-muted px-2 py-1 text-xs"
												aria-label={t['setup.snippetLabel']}><code>{row.snippet}</code></pre>
											<p class="text-xs text-muted-foreground">{t['setup.snippetHint']}</p>
										</div>
									{/if}
								</li>
							{/each}
						</ul>
					</CardContent>
					<CardFooter class="flex flex-wrap gap-2">
						<Button
							type="button"
							variant="outline"
							onclick={() => void loadDiscovery()}
							disabled={isDiscovering}
						>
							<RefreshCw class="size-4" aria-hidden="true" />
							{t['setup.step1.recheck']}
						</Button>
						<Button type="button" onclick={() => void changeStep(2)}>
							{t['setup.step1.continue']}
							<ArrowRight class="size-4" aria-hidden="true" />
						</Button>
					</CardFooter>
				{:else if step === 2}
					<form
						novalidate
						onsubmit={(event) => {
							event.preventDefault();
							void goToReview();
						}}
					>
						<CardContent class="grid gap-4">
							{#if errors.length > 0}
								<div
									bind:this={errorSummaryElement}
									tabindex="-1"
									role="alert"
									class="rounded-lg border border-destructive/50 bg-destructive/5 p-3 outline-none"
									data-testid="setup-error-summary"
								>
									<h2 class="text-sm font-semibold text-destructive">
										{t['setup.errorSummaryTitle']}
									</h2>
									<ul class="mt-1 list-inside list-disc text-sm text-destructive">
										{#each errors as error (error.field)}
											<li>
												{#if error.field === 'confirmSaved'}
													<span>{t[error.messageKey]}</span>
												{:else}
													<a
														href={`#${FIELD_INPUT_IDS[error.field as FieldId]}`}
														class="inline-flex min-h-6 items-center underline underline-offset-2"
														onclick={(event) => {
															event.preventDefault();
															void focusField(error.field as FieldId);
														}}
													>
														{t[error.messageKey]}
													</a>
												{/if}
											</li>
										{/each}
									</ul>
								</div>
							{/if}

							<div class="grid gap-2">
								<div class="flex flex-wrap items-center justify-between gap-2">
									<Label for="setupOrganizationName">{t['setup.organizationName']}</Label>
									<Badge
										variant={isOrganizationEdited ? 'outline' : 'secondary'}
										data-testid="setup-organization-provenance"
									>
										{#if isOrganizationEdited}
											<Info class="size-3" aria-hidden="true" />
											{t['setup.badge.edited']}
										{:else}
											<CircleCheck class="size-3" aria-hidden="true" />
											{t['setup.badge.detected']}
										{/if}
									</Badge>
								</div>
								<Input
									id="setupOrganizationName"
									bind:value={organizationName}
									autocomplete="organization"
									placeholder={t['auth.setup.workspacePlaceholder']}
									aria-invalid={organizationError ? 'true' : undefined}
									aria-describedby={organizationError ? 'setup-organizationName-error' : undefined}
									oninput={() => {
										isOrganizationTouched = true;
									}}
								/>
								{#if organizationError}
									<p id="setup-organizationName-error" class="text-xs text-destructive">
										{organizationError}
									</p>
								{/if}
							</div>

							<div class="grid gap-2">
								<Label for="setupAdminEmail">{t['setup.adminEmail']}</Label>
								<Input
									id="setupAdminEmail"
									type="email"
									bind:value={adminEmail}
									autocomplete="username"
									placeholder={t['auth.setup.adminEmailPlaceholder']}
									aria-invalid={adminEmailError ? 'true' : undefined}
									aria-describedby={adminEmailError
										? 'setup-adminEmail-hint setup-adminEmail-error'
										: 'setup-adminEmail-hint'}
								/>
								<p id="setup-adminEmail-hint" class="text-xs text-muted-foreground">
									{t['setup.adminEmailHint']}
								</p>
								{#if adminEmailError}
									<p id="setup-adminEmail-error" class="text-xs text-destructive">
										{adminEmailError}
									</p>
								{/if}
							</div>

							<div class="grid gap-1">
								<PasswordGeneratorField
									id="setupAdminPassword"
									label={t['auth.setup.adminPassword']}
									bind:value={adminPassword}
									minlength={15}
									required={true}
									placeholder={t['auth.setup.adminPasswordPlaceholder']}
									disabled={isSubmitting}
									mode="self"
									invalid={adminPasswordError !== null}
									errorId={adminPasswordError ? 'setup-adminPassword-error' : undefined}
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
								{#if adminPasswordError}
									<p id="setup-adminPassword-error" class="text-xs text-destructive">
										{adminPasswordError}
									</p>
								{/if}
							</div>

							{#if hasGeneratedBootstrapPassword && !hasCopiedBootstrapPassword}
								<label
									for="setup-confirm-saved"
									class="flex min-h-6 cursor-pointer items-center gap-2 text-xs text-muted-foreground"
								>
									<input
										id="setup-confirm-saved"
										type="checkbox"
										bind:checked={hasConfirmedBootstrapSave}
										class="size-4 rounded border-input accent-primary"
										aria-invalid={confirmSavedError ? 'true' : undefined}
										aria-describedby={confirmSavedError ? 'setup-confirmSaved-error' : undefined}
									/>
									<span>{t['bootstrap.confirmSavedPassword']}</span>
								</label>
							{/if}
							{#if confirmSavedError}
								<p id="setup-confirmSaved-error" class="text-xs text-destructive">
									{confirmSavedError}
								</p>
							{/if}
						</CardContent>
						<CardFooter class="flex flex-wrap gap-2">
							<Button
								type="button"
								variant="outline"
								onclick={() => void changeStep(1)}
								disabled={isSubmitting}
							>
								<ArrowLeft class="size-4" aria-hidden="true" />
								{t['setup.step2.back']}
							</Button>
							<Button type="submit" disabled={isSubmitting}>
								{t['setup.step2.review']}
								<ArrowRight class="size-4" aria-hidden="true" />
							</Button>
						</CardFooter>
					</form>
				{:else}
					<form
						novalidate
						onsubmit={(event) => {
							event.preventDefault();
							void handleCreate();
						}}
					>
						<CardContent class="grid gap-4">
							<ul class="grid gap-4 text-sm">
								<li
									class="flex flex-wrap items-start justify-between gap-2 border-b border-border pb-3"
								>
									<div>
										<p class="font-medium text-muted-foreground">
											{t['setup.step3.organization']}
										</p>
										<p class="mt-0.5">{organizationName.trim()}</p>
									</div>
									<Button
										type="button"
										variant="outline"
										size="sm"
										onclick={() => void changeStep(2)}
									>
										{t['setup.step3.change']}
										<span class="sr-only"> {t['setup.step3.organization']}</span>
									</Button>
								</li>
								<li
									class="flex flex-wrap items-start justify-between gap-2 border-b border-border pb-3"
								>
									<div>
										<p class="font-medium text-muted-foreground">{t['setup.step3.email']}</p>
										<p class="mt-0.5">{adminEmail.trim()}</p>
									</div>
									<Button
										type="button"
										variant="outline"
										size="sm"
										onclick={() => void changeStep(2)}
									>
										{t['setup.step3.change']}
										<span class="sr-only"> {t['setup.step3.email']}</span>
									</Button>
								</li>
								<li class="flex flex-wrap items-start justify-between gap-2">
									<div>
										<p class="font-medium text-muted-foreground">
											{t['setup.step3.password']}
										</p>
										<p class="mt-0.5">{t['setup.step3.passwordSet']}</p>
									</div>
									<Button
										type="button"
										variant="outline"
										size="sm"
										onclick={() => void changeStep(2)}
									>
										{t['setup.step3.change']}
										<span class="sr-only"> {t['setup.step3.password']}</span>
									</Button>
								</li>
							</ul>

							{#if summary && summary.needsAttention > 0}
								<p class="text-sm text-muted-foreground">
									{format('setup.step3.warningAttention', { count: summary.needsAttention })}
								</p>
								<Button
									type="button"
									variant="ghost"
									onclick={() => void changeStep(1)}
									disabled={isSubmitting}
								>
									{t['setup.step3.backToEnvironment']}
								</Button>
							{/if}

							{#if submitError}
								<div
									bind:this={submitErrorElement}
									tabindex="-1"
									role="alert"
									class="rounded-lg border border-destructive/50 bg-destructive/5 p-3 text-sm text-destructive outline-none"
								>
									{submitError}
								</div>
								{#if hasConflict}
									<Button type="button" variant="outline" onclick={() => void goto('/login')}>
										{t['setup.conflictAction']}
									</Button>
								{/if}
							{/if}
						</CardContent>
						<CardFooter class="flex flex-wrap gap-2">
							<Button
								type="button"
								variant="outline"
								onclick={() => void changeStep(2)}
								disabled={isSubmitting}
							>
								<ArrowLeft class="size-4" aria-hidden="true" />
								{t['setup.step3.back']}
							</Button>
							<Button type="submit" disabled={isSubmitting}>
								{t['setup.step3.submit']}
							</Button>
						</CardFooter>
					</form>
				{/if}
			</Card>
		{/if}
	</div>
</div>
