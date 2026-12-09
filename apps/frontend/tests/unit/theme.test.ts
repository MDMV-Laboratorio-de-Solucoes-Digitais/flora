import { describe, expect, it } from 'vitest';
import { ThemeStore } from '$lib/state/ThemeStore.svelte';
import {
	THEME_STORAGE_KEY,
	applyThemePreference,
	applyThemeSetting,
	parseThemePreference,
	parseThemeSetting,
	resolveInitialTheme,
	resolveThemeSetting,
	type ThemeMediaQueryLike,
	type ThemeRootLike,
	type ThemeStorageLike
} from '$lib/utils/theme';

function createMemoryStorage(initial: Record<string, string> = {}): ThemeStorageLike & {
	data: Map<string, string>;
} {
	const data = new Map<string, string>(Object.entries(initial));
	return {
		data,
		getItem(key: string) {
			return data.get(key) ?? null;
		},
		setItem(key: string, value: string) {
			data.set(key, value);
		}
	};
}

function createFakeRoot(isInitiallyDark = false): ThemeRootLike & { isDark: () => boolean } {
	const tokens = new Set<string>(isInitiallyDark ? ['dark'] : []);
	return {
		isDark: () => tokens.has('dark'),
		classList: {
			contains(token: string) {
				return tokens.has(token);
			},
			toggle(token: string, shouldForce?: boolean) {
				const shouldAdd = shouldForce ?? !tokens.has(token);
				if (shouldAdd) {
					tokens.add(token);
					return true;
				}
				tokens.delete(token);
				return false;
			}
		}
	};
}

describe('theme utilities', () => {
	it('parses only explicit light and dark values', () => {
		expect(parseThemePreference('light')).toBe('light');
		expect(parseThemePreference('dark')).toBe('dark');
		expect(parseThemePreference('system')).toBeNull();
		expect(parseThemePreference('')).toBeNull();
		expect(parseThemePreference(null)).toBeNull();
		expect(parseThemePreference(undefined)).toBeNull();
	});

	it('resolves initial theme from storage first, falling back to root class or light', () => {
		expect(
			resolveInitialTheme({
				storage: createMemoryStorage({ [THEME_STORAGE_KEY]: 'dark' }),
				root: createFakeRoot(false)
			})
		).toBe('dark');

		expect(
			resolveInitialTheme({
				storage: createMemoryStorage({ [THEME_STORAGE_KEY]: 'light' }),
				root: createFakeRoot(true)
			})
		).toBe('light');

		expect(
			resolveInitialTheme({
				storage: createMemoryStorage({ [THEME_STORAGE_KEY]: 'unexpected' }),
				root: createFakeRoot(true)
			})
		).toBe('dark');

		expect(
			resolveInitialTheme({
				storage: {
					getItem() {
						throw new Error('storage blocked');
					},
					setItem() {}
				},
				root: createFakeRoot(true)
			})
		).toBe('dark');

		expect(resolveInitialTheme({ storage: null, root: null })).toBe('light');
	});

	it('applies dark class and persists preference without failing when storage throws', () => {
		const storage = createMemoryStorage();
		const root = createFakeRoot(false);

		expect(applyThemePreference('dark', { storage, root })).toBe('dark');
		expect(root.isDark()).toBe(true);
		expect(storage.data.get(THEME_STORAGE_KEY)).toBe('dark');

		expect(applyThemePreference('light', { storage, root })).toBe('light');
		expect(root.isDark()).toBe(false);
		expect(storage.data.get(THEME_STORAGE_KEY)).toBe('light');

		const brokenStorage: ThemeStorageLike = {
			getItem: () => null,
			setItem() {
				throw new Error('quota exceeded');
			}
		};
		expect(applyThemePreference('dark', { storage: brokenStorage, root })).toBe('dark');
		expect(root.isDark()).toBe(true);
	});
});

function isOsDark(): boolean {
	return true;
}

function isOsLight(): boolean {
	return false;
}

function createFakeMedia(
	isInitiallyDark: boolean
): ThemeMediaQueryLike & { setDark: (isNextDark: boolean) => void } {
	let isDarkNow = isInitiallyDark;
	const listeners = new Set<(event: { matches: boolean }) => void>();
	return {
		get matches() {
			return isDarkNow;
		},
		addEventListener: (_type, listener) => {
			listeners.add(listener);
		},
		removeEventListener: (_type, listener) => {
			listeners.delete(listener);
		},
		setDark(isNextDark: boolean) {
			isDarkNow = isNextDark;
			for (const listener of listeners) listener({ matches: isNextDark });
		}
	};
}

describe('theme system setting (188)', () => {
	it('parses system as a setting but not as a resolved preference', () => {
		expect(parseThemeSetting('system')).toBe('system');
		expect(parseThemeSetting('light')).toBe('light');
		expect(parseThemeSetting('dark')).toBe('dark');
		expect(parseThemeSetting('unexpected')).toBeNull();
		expect(parseThemeSetting(null)).toBeNull();
	});

	it('resolves absent or system setting from the OS preference, explicit choices win', () => {
		expect(
			resolveInitialTheme({ storage: createMemoryStorage(), root: null, prefersDark: isOsDark })
		).toBe('dark');
		expect(
			resolveInitialTheme({ storage: createMemoryStorage(), root: null, prefersDark: isOsLight })
		).toBe('light');
		expect(
			resolveInitialTheme({
				storage: createMemoryStorage({ [THEME_STORAGE_KEY]: 'system' }),
				root: null,
				prefersDark: isOsDark
			})
		).toBe('dark');
		expect(
			resolveInitialTheme({
				storage: createMemoryStorage({ [THEME_STORAGE_KEY]: 'light' }),
				root: null,
				prefersDark: isOsDark
			})
		).toBe('light');
		expect(
			resolveInitialTheme({
				storage: createMemoryStorage({ [THEME_STORAGE_KEY]: 'dark' }),
				root: null,
				prefersDark: isOsLight
			})
		).toBe('dark');
	});

	it('falls back to root class when the OS preference is unavailable', () => {
		expect(
			resolveInitialTheme({ storage: null, root: createFakeRoot(true), prefersDark: () => null })
		).toBe('dark');
		expect(
			resolveInitialTheme({ storage: null, root: createFakeRoot(false), prefersDark: () => null })
		).toBe('light');
	});

	it('resolves setting to system when absent, invalid, or storage is blocked', () => {
		expect(resolveThemeSetting({ storage: createMemoryStorage() })).toBe('system');
		expect(
			resolveThemeSetting({ storage: createMemoryStorage({ [THEME_STORAGE_KEY]: 'unexpected' }) })
		).toBe('system');
		expect(
			resolveThemeSetting({ storage: createMemoryStorage({ [THEME_STORAGE_KEY]: 'dark' }) })
		).toBe('dark');
		expect(
			resolveThemeSetting({
				storage: {
					getItem() {
						throw new Error('storage blocked');
					},
					setItem() {}
				}
			})
		).toBe('system');
	});

	it('persists the system setting and applies the OS-resolved theme', () => {
		const storage = createMemoryStorage();
		const root = createFakeRoot(false);
		expect(applyThemeSetting('system', { storage, root, prefersDark: () => true })).toBe('dark');
		expect(root.isDark()).toBe(true);
		expect(storage.data.get(THEME_STORAGE_KEY)).toBe('system');
		expect(applyThemeSetting('light', { storage, root, prefersDark: () => true })).toBe('light');
		expect(root.isDark()).toBe(false);
		expect(storage.data.get(THEME_STORAGE_KEY)).toBe('light');
	});

	it('falls back to the root dark class when the OS preference is unknown while applying system (188 ACR)', () => {
		const storage = createMemoryStorage();
		const root = createFakeRoot(true);
		expect(applyThemeSetting('system', { storage, root, prefersDark: () => null })).toBe('dark');
		expect(root.isDark()).toBe(true);
		expect(storage.data.get(THEME_STORAGE_KEY)).toBe('system');
	});

	it('store follows live OS changes only while the setting is system', () => {
		const storage = createMemoryStorage({ [THEME_STORAGE_KEY]: 'system' });
		const root = createFakeRoot(false);
		const media = createFakeMedia(true);
		const store = new ThemeStore();
		expect(store.syncFromEnvironment({ storage, root, mediaQuery: media })).toBe('dark');
		expect(store.setting).toBe('system');
		expect(store.theme).toBe('dark');
		media.setDark(false);
		expect(store.theme).toBe('light');
		expect(root.isDark()).toBe(false);
		expect(store.setTheme('dark', { storage, root, mediaQuery: media })).toBe('dark');
		expect(store.setting).toBe('dark');
		media.setDark(true);
		expect(store.theme).toBe('dark');
		media.setDark(false);
		expect(store.theme).toBe('dark');
	});
});

describe('ThemeStore', () => {
	it('synchronizes initial state from environment and switches themes', () => {
		const storage = createMemoryStorage({ [THEME_STORAGE_KEY]: 'dark' });
		const root = createFakeRoot(false);
		const store = new ThemeStore();

		expect(store.theme).toBe('light');
		expect(store.syncFromEnvironment({ storage, root })).toBe('dark');
		expect(store.theme).toBe('dark');
		expect(root.isDark()).toBe(true);

		expect(store.setTheme('light', { storage, root })).toBe('light');
		expect(store.theme).toBe('light');
		expect(root.isDark()).toBe(false);
		expect(storage.data.get(THEME_STORAGE_KEY)).toBe('light');
	});
});
