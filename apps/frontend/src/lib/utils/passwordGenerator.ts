const UPPER = 'ABCDEFGHJKLMNPQRSTUVWXYZ';
const LOWER = 'abcdefghijkmnopqrstuvwxyz';
const DIGITS = '23456789';
const SPECIAL = '!@%+=';

export const FLORA_PASSWORD_ALPHABET = `${UPPER}${LOWER}${DIGITS}${SPECIAL}`;
const BACKEND_SPECIAL_CHARS = '!@#$%^&*()_+-=[]{}|;:,.<>?';
const GROUP_COUNT = 4;
const GROUP_LEN = 6;
const TOTAL_RANDOM_CHARS = GROUP_COUNT * GROUP_LEN;
const REJECTION_LIMIT = 256 - (256 % FLORA_PASSWORD_ALPHABET.length); // 248

function defaultRandomBytes(length: number): Uint8Array {
	const buffer = new Uint8Array(length);
	crypto.getRandomValues(buffer);
	return buffer;
}

/**
 * Validates a password against the exact policy enforced by
 * `flora-core/src/services/password_service.rs` and `utils/validation.rs`.
 */
export function isValidFloraPassword(password: string): boolean {
	const chars = [...password];
	if (chars.length < 15 || chars.length > 1024) {
		return false;
	}
	let hasUpper = false;
	let hasLower = false;
	let hasDigit = false;
	let hasSpecial = false;
	for (const ch of chars) {
		if (ch >= 'A' && ch <= 'Z') hasUpper = true;
		else if (ch >= 'a' && ch <= 'z') hasLower = true;
		else if (ch >= '0' && ch <= '9') hasDigit = true;
		else if (BACKEND_SPECIAL_CHARS.includes(ch)) hasSpecial = true;
	}
	return hasUpper && hasLower && hasDigit && hasSpecial;
}

function appendAcceptedBytes(picked: string[], bytes: Uint8Array): void {
	for (const byte of bytes) {
		if (byte >= REJECTION_LIMIT) {
			continue;
		}
		picked.push(FLORA_PASSWORD_ALPHABET[byte % FLORA_PASSWORD_ALPHABET.length]);
		if (picked.length === TOTAL_RANDOM_CHARS) {
			return;
		}
	}
}

function pickRandomChars(randomBytes: (length: number) => Uint8Array): string[] {
	const picked: string[] = [];
	while (picked.length < TOTAL_RANDOM_CHARS) {
		const needed = TOTAL_RANDOM_CHARS - picked.length;
		const bytes = randomBytes(Math.max(needed * 2, TOTAL_RANDOM_CHARS));
		appendAcceptedBytes(picked, bytes);
	}
	return picked;
}

/**
 * Generates a strong, unbiased CSPRNG password formatted as `xxxxxx-xxxxxx-xxxxxx-xxxxxx`
 * (~142.9 bits of entropy, zero homoglyphs `0O1lI`, no `$`/quotes/slashes).
 */
export function generateFloraPassword(
	randomBytes: (length: number) => Uint8Array = defaultRandomBytes
): string {
	for (;;) {
		const picked = pickRandomChars(randomBytes);
		const candidate = [
			picked.slice(0, 6).join(''),
			picked.slice(6, 12).join(''),
			picked.slice(12, 18).join(''),
			picked.slice(18, 24).join('')
		].join('-');

		if (isValidFloraPassword(candidate)) {
			return candidate;
		}
	}
}

export interface BootstrapPasswordGuardInput {
	isGenerated: boolean;
	isCopied: boolean;
	isConfirmedSaved: boolean;
}

/**
 * Prevents irreversible one-shot bootstrap lockout when an operator generates a strong
 * password via the generator button without copying or confirming they saved it.
 */
export function canSubmitGeneratedBootstrapPassword({
	isGenerated,
	isCopied,
	isConfirmedSaved
}: BootstrapPasswordGuardInput): boolean {
	return !isGenerated || isCopied || isConfirmedSaved;
}
