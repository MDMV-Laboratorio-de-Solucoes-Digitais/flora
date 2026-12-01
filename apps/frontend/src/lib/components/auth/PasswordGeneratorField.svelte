<script lang="ts">
	import { Check, Copy, Eye, EyeOff, Sparkles } from '@lucide/svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { t } from '$lib/i18n';
	import { generateFloraPassword } from '$lib/utils/passwordGenerator';

	interface Properties {
		id: string;
		label: string;
		value?: string;
		placeholder?: string;
		minlength?: number;
		required?: boolean;
		disabled?: boolean;
		mode?: 'self' | 'admin-provision';
	}

	let {
		id,
		label,
		value = $bindable(''),
		placeholder = '',
		minlength = 15,
		required = false,
		disabled = false,
		mode = 'self'
	}: Properties = $props();

	let isRevealed = $state(false);
	let isCopied = $state(false);
	let statusMessage = $state('');
	let inputElement = $state<HTMLInputElement | null>(null);

	const inputType = $derived(isRevealed ? 'text' : 'password');
	const isAdminProvision = $derived(mode === 'admin-provision');
	const autocompleteAttribute = $derived(isAdminProvision ? 'off' : 'new-password');

	function handleGenerate(): void {
		value = generateFloraPassword();
		isRevealed = true;
		isCopied = false;
		statusMessage = t['password.generatedStatus'];
	}

	function handleToggleReveal(): void {
		isRevealed = !isRevealed;
	}

	async function handleCopy(): Promise<void> {
		if (!value) {
			return;
		}
		if (typeof navigator !== 'undefined' && navigator.clipboard?.writeText) {
			try {
				await navigator.clipboard.writeText(value);
				isCopied = true;
				statusMessage = t['password.copiedStatus'];
				return;
			} catch {
				// Fallback below selects the visible/revealed input for manual copy.
			}
		}
		isRevealed = true;
		if (inputElement) {
			inputElement.focus();
			inputElement.select();
		}
		isCopied = false;
		statusMessage = t['password.copyFallbackStatus'];
	}
</script>

<div class="grid gap-2">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<Label for={id}>{label}</Label>
		<div class="flex flex-wrap items-center gap-1.5">
			<Button
				type="button"
				variant="outline"
				size="sm"
				class="h-7 gap-1 px-2 text-xs"
				onclick={handleGenerate}
				{disabled}
			>
				<Sparkles class="size-3.5" aria-hidden="true" />
				<span>{t['password.generate']}</span>
			</Button>
			<Button
				type="button"
				variant="outline"
				size="sm"
				class="h-7 gap-1 px-2 text-xs"
				onclick={handleCopy}
				disabled={disabled || !value}
			>
				{#if isCopied}
					<Check class="size-3.5" aria-hidden="true" />
					<span>{t['password.copied']}</span>
				{:else}
					<Copy class="size-3.5" aria-hidden="true" />
					<span>{t['password.copy']}</span>
				{/if}
			</Button>
			<Button
				type="button"
				variant="ghost"
				size="sm"
				class="h-7 gap-1 px-2 text-xs"
				onclick={handleToggleReveal}
				aria-pressed={isRevealed}
				{disabled}
			>
				{#if isRevealed}
					<EyeOff class="size-3.5" aria-hidden="true" />
					<span>{t['password.hide']}</span>
				{:else}
					<Eye class="size-3.5" aria-hidden="true" />
					<span>{t['password.show']}</span>
				{/if}
			</Button>
		</div>
	</div>

	<Input
		{id}
		bind:ref={inputElement}
		type={inputType}
		bind:value
		{minlength}
		{required}
		{disabled}
		{placeholder}
		autocomplete={autocompleteAttribute}
		data-1p-ignore={isAdminProvision ? 'true' : undefined}
		data-bwignore={isAdminProvision ? 'true' : undefined}
		data-lpignore={isAdminProvision ? 'true' : undefined}
		aria-describedby={`${id}-hint`}
		class="font-mono text-sm"
	/>

	<p id={`${id}-hint`} class="text-xs text-muted-foreground">
		{t['password.hint']}
	</p>

	{#if statusMessage}
		<p role="status" aria-live="polite" class="text-xs font-medium text-primary">
			{statusMessage}
		</p>
	{/if}
</div>
