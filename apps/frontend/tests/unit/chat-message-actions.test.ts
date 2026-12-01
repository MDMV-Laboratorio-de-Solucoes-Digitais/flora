import { describe, expect, it } from 'vitest';
import { canManageMessage, messageActionEndpoint } from '../../src/lib/utils/chatActions';

describe('canManageMessage', () => {
	it('returns true when the current user authored the message', () => {
		expect(canManageMessage({ authorId: 'user-1' }, 'user-1')).toBe(true);
	});

	it('returns false when the message belongs to another author', () => {
		expect(canManageMessage({ authorId: 'user-1' }, 'user-2')).toBe(false);
	});

	it('returns false when there is no signed-in user id', () => {
		expect(canManageMessage({ authorId: 'user-1' }, null)).toBe(false);
		expect(canManageMessage({ authorId: 'user-1' }, undefined)).toBe(false);
		expect(canManageMessage({ authorId: 'user-1' }, '')).toBe(false);
	});
});

describe('messageActionEndpoint', () => {
	it('builds the channel message endpoint and encodes both ids', () => {
		expect(messageActionEndpoint('chan/1', 'msg 2')).toBe(
			'/api/v1/channels/chan%2F1/messages/msg%202'
		);
	});
});
