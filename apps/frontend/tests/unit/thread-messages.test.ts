import { describe, expect, it } from 'vitest';
import type { Message } from '../../src/lib/types/models';
import { partitionThreadMessages } from '../../src/lib/utils/threadMessages';

function message(id: string, threadId: string | null = null): Message {
	return {
		id,
		channelId: 'channel-1',
		authorId: 'user-1',
		authorName: 'Alice Admin',
		authorAvatarUrl: null,
		content: `content ${id}`,
		threadId,
		fileAttachments: [],
		createdAt: '2026-12-02T00:00:00Z',
		updatedAt: null,
		isEdited: false
	};
}

describe('partitionThreadMessages', () => {
	it('returns empty partitions for an empty list', () => {
		const partition = partitionThreadMessages([]);
		expect(partition.roots).toEqual([]);
		expect(partition.repliesByParent.size).toBe(0);
		expect(partition.orphanReplies).toEqual([]);
	});

	it('keeps root-only messages as roots with no replies or orphans', () => {
		const partition = partitionThreadMessages([message('a'), message('b')]);
		expect(partition.roots.map((m) => m.id)).toEqual(['a', 'b']);
		expect(partition.repliesByParent.size).toBe(0);
		expect(partition.orphanReplies).toEqual([]);
	});

	it('groups replies by parent and preserves order', () => {
		const partition = partitionThreadMessages([
			message('root'),
			message('r1', 'root'),
			message('r2', 'root'),
			message('other')
		]);
		expect(partition.roots.map((m) => m.id)).toEqual(['root', 'other']);
		expect(partition.repliesByParent.get('root')?.map((m) => m.id)).toEqual(['r1', 'r2']);
		expect(partition.orphanReplies).toEqual([]);
	});

	it('surfaces replies whose parent is absent as orphans', () => {
		const partition = partitionThreadMessages([message('r1', 'deleted-parent'), message('root')]);
		expect(partition.roots.map((m) => m.id)).toEqual(['root']);
		expect(partition.orphanReplies.map((m) => m.id)).toEqual(['r1']);
		expect(partition.repliesByParent.get('deleted-parent')?.map((m) => m.id)).toEqual(['r1']);
	});

	it('does not mark a reply orphan when its parent is still present', () => {
		const partition = partitionThreadMessages([message('root'), message('r1', 'root')]);
		expect(partition.orphanReplies).toEqual([]);
	});

	it('handles multiple orphan parents independently', () => {
		const partition = partitionThreadMessages([
			message('a', 'gone-1'),
			message('b', 'gone-2'),
			message('c', 'gone-1')
		]);
		expect(partition.orphanReplies.map((m) => m.id)).toEqual(['a', 'b', 'c']);
		expect(partition.repliesByParent.get('gone-1')?.map((m) => m.id)).toEqual(['a', 'c']);
		expect(partition.repliesByParent.get('gone-2')?.map((m) => m.id)).toEqual(['b']);
	});
});
