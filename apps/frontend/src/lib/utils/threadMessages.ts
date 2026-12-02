import type { Message } from '$lib/types/models';

export interface ThreadPartition {
	/** Mensagens raiz (sem `threadId`), na ordem recebida. */
	roots: Message[];
	/** Respostas agrupadas pelo id da mensagem-pai. */
	repliesByParent: Map<string, Message[]>;
	/** Respostas cujo pai não está no conjunto recebido (pai excluído/ausente). */
	orphanReplies: Message[];
}

/**
 * Partition chat messages into roots, replies grouped by parent and replies whose
 * parent is no longer present. Pure and order-preserving: the store already sorts
 * messages by timeline, so no re-sorting happens here.
 */
export function partitionThreadMessages(messages: readonly Message[]): ThreadPartition {
	const roots: Message[] = [];
	const rootIds = new Set<string>();
	for (const message of messages) {
		if (message.threadId) continue;
		roots.push(message);
		rootIds.add(message.id);
	}

	const repliesByParent = new Map<string, Message[]>();
	const orphanReplies: Message[] = [];
	for (const message of messages) {
		const parentId = message.threadId;
		if (!parentId) continue;
		const siblings = repliesByParent.get(parentId);
		if (siblings) {
			siblings.push(message);
		} else {
			repliesByParent.set(parentId, [message]);
		}
		if (!rootIds.has(parentId)) {
			orphanReplies.push(message);
		}
	}

	return { roots, repliesByParent, orphanReplies };
}
