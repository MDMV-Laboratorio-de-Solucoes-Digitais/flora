import {
	applyThemeSetting,
	resolveInitialTheme,
	resolveMediaQuery,
	resolveThemeSetting,
	syncThemeClass,
	type ThemeEnvironmentOptions,
	type ThemeMediaQueryLike,
	type ThemePreference,
	type ThemeSetting
} from '$lib/utils/theme';

export class ThemeStore {
	#mediaQuery: ThemeMediaQueryLike | null = null;
	#mediaListener: ((event: { matches: boolean }) => void) | null = null;

	theme = $state<ThemePreference>('light');
	setting = $state<ThemeSetting>('system');

	#unsubscribeMedia(): void {
		if (!this.#mediaQuery || !this.#mediaListener) return;
		this.#mediaQuery.removeEventListener('change', this.#mediaListener);
		this.#mediaQuery = null;
		this.#mediaListener = null;
	}

	#subscribeMediaIfSystem(options?: ThemeEnvironmentOptions): void {
		this.#unsubscribeMedia();
		if (this.setting !== 'system') return;
		const media = resolveMediaQuery(options);
		if (!media) return;
		const listener = (event: { matches: boolean }) => {
			if (this.setting !== 'system') return;
			this.theme = event.matches ? 'dark' : 'light';
			syncThemeClass(this.theme, options);
		};
		this.#mediaQuery = media;
		this.#mediaListener = listener;
		media.addEventListener('change', listener);
	}

	syncFromEnvironment(options?: ThemeEnvironmentOptions): ThemePreference {
		this.setting = resolveThemeSetting(options);
		const resolved = resolveInitialTheme(options);
		this.theme = resolved;
		this.#subscribeMediaIfSystem(options);
		return syncThemeClass(resolved, options);
	}

	setTheme(next: ThemeSetting, options?: ThemeEnvironmentOptions): ThemePreference {
		const applied = applyThemeSetting(next, options);
		this.setting = next;
		this.theme = applied;
		this.#subscribeMediaIfSystem(options);
		return applied;
	}
}

export const themeStore = new ThemeStore();
