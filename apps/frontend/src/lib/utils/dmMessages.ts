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
