import { describe, expect, it } from 'vitest';
import { backendErrorMessage, t } from '$lib/i18n';
import {
	FLORA_PASSWORD_ALPHABET,
	canSubmitGeneratedBootstrapPassword,
	generateFloraPassword,
	isValidFloraPassword
} from '$lib/utils/passwordGenerator';

describe('passwordGenerator', () => {
	it('generates 27-char grouped passwords passing isValidFloraPassword with zero homoglyphs', () => {
		expect.assertions(1002);
		const pattern = /^[A-Za-z2-9!@%+=]{6}(-[A-Za-z2-9!@%+=]{6}){3}$/;
		const forbidden = /[0O1lI$"'`\\/\s]/;

		expect(FLORA_PASSWORD_ALPHABET.length).toBe(62);
		expect(forbidden.test(FLORA_PASSWORD_ALPHABET)).toBe(false);

		for (let index = 0; index < 250; index += 1) {
			const pw = generateFloraPassword();
			expect(pw).toHaveLength(27);
			expect(pattern.test(pw)).toBe(true);
			expect(forbidden.test(pw)).toBe(false);
			expect(isValidFloraPassword(pw)).toBe(true);
		}
	});

	it('uses unbiased byte rejection sampling (< 248) and retries whole candidate when missing a class', () => {
		expect.assertions(3);
		let calls = 0;
		const mockRandomBytes = (length_: number): Uint8Array => {
			calls += 1;
			if (calls === 1) {
				const buffer = new Uint8Array(length_);
				buffer[0] = 248;
				buffer[1] = 255;
				buffer.fill(0, 2);
				return buffer;
			}
			const buffer = new Uint8Array(length_);
			const seed = [0, 24, 49, 57];
			for (let index = 0; index < length_; index += 1) {
				buffer[index] = seed[index % seed.length];
			}
			return buffer;
		};

		const pw = generateFloraPassword(mockRandomBytes);
		expect(calls).toBe(2);
		expect(pw).toHaveLength(27);
		expect(isValidFloraPassword(pw)).toBe(true);
	});

	it('matches backend PasswordService rules in isValidFloraPassword', () => {
		expect.assertions(6);
		expect(isValidFloraPassword('Short1!aaaaaaa')).toBe(false);
		expect(isValidFloraPassword('alllowercase1!aa')).toBe(false);
		expect(isValidFloraPassword('ALLUPPERCASE1!AA')).toBe(false);
		expect(isValidFloraPassword('NoDigitsHere!AAA')).toBe(false);
		expect(isValidFloraPassword('NoSpecialChars123A')).toBe(false);
		expect(isValidFloraPassword('ValidPass12345!@')).toBe(true);
	});

	it('gates generated bootstrap submission until copied or explicitly confirmed', () => {
		expect.assertions(4);
		expect(
			canSubmitGeneratedBootstrapPassword({
				isGenerated: false,
				isCopied: false,
				isConfirmedSaved: false
			})
		).toBe(true);
		expect(
			canSubmitGeneratedBootstrapPassword({
				isGenerated: true,
				isCopied: false,
				isConfirmedSaved: false
			})
		).toBe(false);
		expect(
			canSubmitGeneratedBootstrapPassword({
				isGenerated: true,
				isCopied: true,
				isConfirmedSaved: false
			})
		).toBe(true);
		expect(
			canSubmitGeneratedBootstrapPassword({
				isGenerated: true,
				isCopied: false,
				isConfirmedSaved: true
			})
		).toBe(true);
	});

	it('maps validation_error fields distinctly for admin, member, org, and email', () => {
		expect.assertions(4);
		expect(
			backendErrorMessage(
				{ error: 'validation_error', field: 'admin_password' },
				422,
				'error.bootstrapFailed'
			)
		).toBe(t['error.adminPasswordValidation']);
		expect(
			backendErrorMessage({ error: 'validation_error', field: 'password' }, 422, 'error.validation')
		).toBe(t['error.memberPasswordValidation']);
		expect(
			backendErrorMessage(
				{ error: 'validation_error', field: 'organization_name' },
				422,
				'error.bootstrapFailed'
			)
		).toBe(t['error.organizationNameValidation']);
		expect(
			backendErrorMessage(
				{ error: 'validation_error', field: 'admin_email' },
				422,
				'error.bootstrapFailed'
			)
		).toBe(t['error.adminEmailValidation']);
	});
});
