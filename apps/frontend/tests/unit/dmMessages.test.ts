import { describe, expect, it } from 'vitest';
import {
	applyDmMessageBuffers,
	fetchDmCatchUp,
	mergeDmMessages,
	prependDmMessages
} from '../../src/lib/utils/dmMessages';
import type { DmMessage } from '../../src/lib/api/dms';

function message(id: string, content = id): DmMessage {
	return {
		id,
		conversationId: 'c1',
		senderId: 'u1',
		senderName: 'Alice',
		senderAvatarUrl: null,
		content,
		createdAt: '2026-01-01T00:00:00Z',
		updatedAt: '2026-01-01T00:00:00Z'
	};
}

describe('dmMessages', () => {
	it('applies updates and deletes without mutating the input', () => {
		const input = [message('a'), message('b')];
		const updates = new Map([['a', message('a', 'edited')]]);
		const deletes = new Set(['b']);

		const output = applyDmMessageBuffers(input, updates, deletes);

		expect(output).toEqual([message('a', 'edited')]);
		expect(input).toEqual([message('a'), message('b')]);
	});

	it('merges pending messages, updates and deletes from an in-flight load', () => {
		const result = [message('a'), message('b')];
		const pending = [message('c'), message('a', 'stale')];
		const updates = new Map([['a', message('a', 'edited')]]);
		const deletes = new Set(['b']);

		expect(mergeDmMessages(result, pending, updates, deletes)).toEqual([
			message('a', 'edited'),
			message('c')
		]);
	});

	it('prepends an older page deduplicating by id without mutating inputs', () => {
		const current = [message('c'), message('d')];
		const older = [message('a'), message('b'), message('c', 'duplicada')];

		expect(prependDmMessages(current, older)).toEqual([
			message('a'),
			message('b'),
			message('c'),
			message('d')
		]);
		expect(current).toEqual([message('c'), message('d')]);
		expect(prependDmMessages(current, [])).toEqual(current);
	});

	it('fetches additional pages until a short page', async () => {
		const anchor = message('anchor');
		const first = Array.from({ length: 100 }, (_, index) => message(`p${index + 1}`));
		const second = [message('p101')];
		const cursors: string[] = [];

		const merged = await fetchDmCatchUp(
			'anchor',
			async (after) => {
				cursors.push(after);
				if (after === 'anchor') return first;
				if (after === 'p100') return second;
				return [];
			},
			() => [anchor],
			() => ({ updates: new Map(), deletes: new Set() }),
			() => true
		);

		expect(cursors).toEqual(['anchor', 'p100']);
		expect(merged).toHaveLength(102);
		expect(merged.at(-1)).toEqual(message('p101'));
	});
});
