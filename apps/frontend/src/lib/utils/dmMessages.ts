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

/** Prepends an older page before the current list, deduplicating by id, without mutating inputs. */
export function prependDmMessages(current: DmMessage[], older: DmMessage[]): DmMessage[] {
	const seen = new Set(current.map((message) => message.id));
	return [...older.filter((message) => !seen.has(message.id)), ...current];
}

/** Fetches up to 20 pages (2000 messages) after a cursor, merging against live state. */
export async function fetchDmCatchUp(
	lastId: string,
	fetchPage: (after: string) => Promise<DmMessage[]>,
	readCurrent: () => DmMessage[],
	readBuffers: () => { updates: Map<string, DmMessage>; deletes: Set<string> },
	shouldContinue: () => boolean
): Promise<DmMessage[]> {
	let combined = readCurrent();
	let cursor = lastId;
	for (let page = 0; page < 20; page += 1) {
		if (!shouldContinue()) return readCurrent();
		const missed = await fetchPage(cursor);
		if (!shouldContinue()) return readCurrent();
		const buffers = readBuffers();
		combined = applyDmMessageBuffers(combined, buffers.updates, buffers.deletes);
		combined = mergeDmMessages(combined, [...readCurrent(), ...missed], new Map(), new Set());
		if (missed.length === 0) return combined;
		const next = missed.at(-1)?.id;
		if (!next || missed.length < 100) return combined;
		cursor = next;
	}
	return combined;
}
