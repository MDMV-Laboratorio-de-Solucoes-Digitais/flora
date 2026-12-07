import { describe, expect, it } from 'vitest';
import { toDmMessage } from '../../src/lib/api/dms';

describe('toDmMessage', () => {
	it('maps attachment metadata when the message carries one', () => {
		const message = toDmMessage({
			id: '11111111-1111-1111-1111-111111111111',
			conversation_id: '22222222-2222-2222-2222-222222222222',
			sender_id: '33333333-3333-3333-3333-333333333333',
			sender_name: 'Alice',
			sender_avatar_url: null,
			content: 'com anexo',
			attachment_name: 'nota.txt',
			attachment_mime: 'text/plain',
			attachment_size_bytes: 12,
			created_at: '2026-12-07T00:00:00Z',
			updated_at: '2026-12-07T00:00:00Z'
		});

		expect(message.attachment).toEqual({
			name: 'nota.txt',
			mime: 'text/plain',
			sizeBytes: 12
		});
	});

	it('maps no attachment when the message is text-only', () => {
		const message = toDmMessage({
			id: '11111111-1111-1111-1111-111111111111',
			conversation_id: '22222222-2222-2222-2222-222222222222',
			sender_id: '33333333-3333-3333-3333-333333333333',
			sender_name: null,
			sender_avatar_url: null,
			content: 'sem anexo',
			created_at: '2026-12-07T00:00:00Z',
			updated_at: '2026-12-07T00:00:00Z'
		});

		expect(message.attachment).toBeNull();
	});
});
