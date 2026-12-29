<script lang="ts">
	import { tick } from 'svelte';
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
		invalid?: boolean;
		errorId?: string;
		mode?: 'self' | 'admin-provision';
		ongenerate?: (password: string) => void;
		oncopy?: () => void;
		onmanualinput?: () => void;
	}

	let {
		id,
		label,
		value = $bindable(''),
		placeholder = '',
		minlength = 15,
		required = false,
		disabled = false,
		invalid = false,
		errorId,
		mode = 'self',
		ongenerate,
		oncopy,
		onmanualinput
	}: Properties = $props();

	let isRevealed = $state(false);
	let isCopied = $state(false);
	let statusMessage = $state('');
	let inputElement = $state<HTMLInputElement | null>(null);

	const inputType = $derived(isRevealed ? 'text' : 'password');
	const isAdminProvision = $derived(mode === 'admin-provision');
	const autocompleteAttribute = $derived(isAdminProvision ? 'off' : 'new-password');

	function handleGenerate(): void {
		const next = generateFloraPassword();
		value = next;
		isRevealed = true;
		isCopied = false;
		statusMessage = t['password.generatedStatus'];
		ongenerate?.(next);
	}

	function handleToggleReveal(): void {
		isRevealed = !isRevealed;
		statusMessage = isRevealed ? t['password.statusRevealed'] : t['password.statusHidden'];
	}

	function handleManualInput(): void {
		isCopied = false;
		onmanualinput?.();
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
				oncopy?.();
				return;
			} catch {
				// Fallback below selects the visible/revealed input for manual copy.
			}
		}
		isRevealed = true;
		await tick();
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
		oninput={handleManualInput}
		{minlength}
		{required}
		{disabled}
		{placeholder}
		autocomplete={autocompleteAttribute}
		autocapitalize="off"
		spellcheck={false}
		data-1p-ignore={isAdminProvision ? 'true' : undefined}
		data-bwignore={isAdminProvision ? 'true' : undefined}
		data-lpignore={isAdminProvision ? 'true' : undefined}
		data-protonpass-ignore={isAdminProvision ? 'true' : undefined}
		data-form-type={isAdminProvision ? 'other' : undefined}
		aria-invalid={invalid ? 'true' : undefined}
		aria-describedby={errorId ? `${id}-hint ${errorId}` : `${id}-hint`}
		class="font-mono text-sm"
	/>

	<p id={`${id}-hint`} class="text-xs text-muted-foreground">
		{t['password.hint']}
	</p>

	<p
		role="status"
		aria-live="polite"
		class={statusMessage ? 'text-xs font-medium text-primary' : 'sr-only'}
	>
		{statusMessage}
	</p>
</div>
