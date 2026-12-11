export type ThemePreference = 'light' | 'dark';

/** Persisted setting: an explicit resolved preference, or following the OS (`system`, cycle 188). */
export type ThemeSetting = ThemePreference | 'system';

export const THEME_STORAGE_KEY = 'flora.theme';

const SYSTEM_COLOR_SCHEME_QUERY = '(prefers-color-scheme: dark)';

export interface ThemeStorageLike {
	getItem(key: string): string | null;
	setItem(key: string, value: string): void;
}

export interface ThemeRootLike {
	classList: {
		contains(token: string): boolean;
		toggle(token: string, shouldForce?: boolean): boolean;
	};
}

/** Minimal slice of `MediaQueryList` needed to follow OS theme changes (cycle 188). */
export interface ThemeMediaQueryLike {
	readonly matches: boolean;
	addEventListener(type: 'change', listener: (event: { matches: boolean }) => void): void;
	removeEventListener(type: 'change', listener: (event: { matches: boolean }) => void): void;
}

export interface ThemeEnvironmentOptions {
	storage?: ThemeStorageLike | null;
	root?: ThemeRootLike | null;
	/** Returns true when the OS prefers dark, false for light, null when unknown. */
	prefersDark?: (() => boolean | null) | null;
	/** Injectable media query for live OS-theme tracking; undefined resolves the default env one. */
	mediaQuery?: ThemeMediaQueryLike | null;
}

function getDefaultStorage(): ThemeStorageLike | null {
	try {
		return globalThis.localStorage ?? null;
	} catch {
		return null;
	}
}

function getDefaultRoot(): ThemeRootLike | null {
	try {
		return globalThis.document?.documentElement ?? null;
	} catch {
		return null;
	}
}

function getDefaultMediaQuery(): ThemeMediaQueryLike | null {
	try {
		return globalThis.matchMedia?.(SYSTEM_COLOR_SCHEME_QUERY) ?? null;
	} catch {
		return null;
	}
}

function resolveOptions(options?: ThemeEnvironmentOptions) {
	return {
		storage: options?.storage === undefined ? getDefaultStorage() : options.storage,
		root: options?.root === undefined ? getDefaultRoot() : options.root,
		prefersDark: options?.prefersDark,
		// `undefined` means "use the default env media query"; explicit `null` means none.
		mediaQuery: options?.mediaQuery
	};
}

function readStoredSetting(storage: ThemeStorageLike | null): string | null {
	if (!storage) return null;
	try {
		return storage.getItem(THEME_STORAGE_KEY);
	} catch {
		// Ignore storage access errors in restricted browser contexts.
		return null;
	}
}

export function parseThemePreference(value: string | null | undefined): ThemePreference | null {
	if (value === 'light' || value === 'dark') {
		return value;
	}
	return null;
}

const THEME_SETTINGS = new Set<ThemeSetting>(['light', 'dark', 'system']);

export function parseThemeSetting(value: string | null | undefined): ThemeSetting | null {
	if (value === undefined || value === null) return null;
	return THEME_SETTINGS.has(value as ThemeSetting) ? (value as ThemeSetting) : null;
}

/** Setting implied by storage: absent, invalid, or blocked storage all follow the OS (`system`). */
export function resolveThemeSetting(options?: ThemeEnvironmentOptions): ThemeSetting {
	const { storage } = resolveOptions(options);
	return parseThemeSetting(readStoredSetting(storage)) ?? 'system';
}

function resolveOsPreference(
	prefersDark: ThemeEnvironmentOptions['prefersDark'],
	mediaQuery: ThemeMediaQueryLike | null | undefined
): ThemePreference | null {
	if (typeof prefersDark === 'function') {
		const result = prefersDark();
		if (result === true) return 'dark';
		if (result === false) return 'light';
		return null;
	}
	const media = mediaQuery === undefined ? getDefaultMediaQuery() : mediaQuery;
	if (!media) return null;
	return media.matches ? 'dark' : 'light';
}

export function resolveInitialTheme(options?: ThemeEnvironmentOptions): ThemePreference {
	const resolved = resolveOptions(options);
	const stored = parseThemeSetting(readStoredSetting(resolved.storage));
	if (stored === 'light' || stored === 'dark') {
		return stored;
	}
	const osPreference = resolveOsPreference(resolved.prefersDark, resolved.mediaQuery);
	if (osPreference) {
		return osPreference;
	}
	if (resolved.root?.classList.contains('dark')) {
		return 'dark';
	}
	return 'light';
}

/** Keeps `<meta name="color-scheme">` in sync so native UI follows the chosen theme. */
function syncColorSchemeMeta(theme: ThemePreference): void {
	try {
		globalThis.document?.querySelector('meta[name="color-scheme"]')?.setAttribute('content', theme);
	} catch {
		// Restricted contexts without a document: the class toggle already applied.
	}
}

export function syncThemeClass(
	theme: ThemePreference,
	options?: ThemeEnvironmentOptions
): ThemePreference {
	const { root } = resolveOptions(options);
	root?.classList.toggle('dark', theme === 'dark');
	syncColorSchemeMeta(theme);
	return theme;
}

function persistSetting(setting: ThemeSetting, storage: ThemeStorageLike | null): void {
	if (!storage) return;
	try {
		storage.setItem(THEME_STORAGE_KEY, setting);
	} catch {
		// Ignore storage write errors in restricted browser contexts.
	}
}

export function applyThemePreference(
	theme: ThemePreference,
	options?: ThemeEnvironmentOptions
): ThemePreference {
	const resolved = resolveOptions(options);
	resolved.root?.classList.toggle('dark', theme === 'dark');
	syncColorSchemeMeta(theme);
	persistSetting(theme, resolved.storage);
	return theme;
}

/** Persists a setting (including `system`) and applies its resolved theme immediately. */
export function applyThemeSetting(
	setting: ThemeSetting,
	options?: ThemeEnvironmentOptions
): ThemePreference {
	const resolved = resolveOptions(options);
	const theme: ThemePreference =
		setting === 'system'
			? (resolveOsPreference(resolved.prefersDark, resolved.mediaQuery) ??
				(resolved.root?.classList.contains('dark') ? 'dark' : 'light'))
			: setting;
	resolved.root?.classList.toggle('dark', theme === 'dark');
	syncColorSchemeMeta(theme);
	persistSetting(setting, resolved.storage);
	return theme;
}

/** Returns the media query to track for live OS following, or null when unavailable. */
export function resolveMediaQuery(options?: ThemeEnvironmentOptions): ThemeMediaQueryLike | null {
	if (options?.mediaQuery === undefined) {
		return getDefaultMediaQuery();
	}
	return options.mediaQuery;
}
