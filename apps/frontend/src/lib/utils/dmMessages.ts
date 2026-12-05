import type { DmMessage } from '../api/dms';

/** Applies buffered realtime updates/deletes to a message list without mutating it. */
export function applyDmMessageBuffers(
	messages: DmMessage[],
	updates: Map<string, DmMessage>,
	deletes: Set<string>
): DmMessage[] {
	return messages
		.filter((message) => !deletes.has(message.id))
		.map((message) => updates.get(message.id) ?? message);
}

/** Merges a fetched page with messages that arrived while it was in flight. */
export function mergeDmMessages(
	result: DmMessage[],
	pending: DmMessage[],
	updates: Map<string, DmMessage>,
	deletes: Set<string>
): DmMessage[] {
	const merged = [
		...result.filter((message) => !deletes.has(message.id)),
		...pending.filter(
			(message) => !deletes.has(message.id) && result.every((loaded) => loaded.id !== message.id)
		)
	];
	return applyDmMessageBuffers(merged, updates, deletes);
}

/** Fetches up to 20 pages (2000 messages) after a cursor, merging idempotently. */
export async function fetchDmCatchUp(
	existing: DmMessage[],
	lastId: string,
	fetchPage: (after: string) => Promise<DmMessage[]>
): Promise<DmMessage[]> {
	let combined = existing;
	let cursor = lastId;
	for (let page = 0; page < 20; page += 1) {
		const missed = await fetchPage(cursor);
		if (missed.length === 0) break;
		combined = mergeDmMessages(combined, missed, new Map(), new Set());
		const next = missed.at(-1)?.id;
		if (!next || missed.length < 100) break;
		cursor = next;
	}
	return combined;
}
