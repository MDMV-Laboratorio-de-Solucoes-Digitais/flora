import type { Message } from '$lib/types/models';

/**
 * Indica se o usuário autenticado pode editar/excluir a mensagem.
 * Regra pura de propriedade: apenas o próprio autor gerencia a mensagem.
 */
export function canManageMessage(
	message: Pick<Message, 'authorId'>,
	currentUserId: string | null | undefined
): boolean {
	return Boolean(currentUserId) && message.authorId === currentUserId;
}

/** Monta o endpoint REST de uma mensagem, codificando os identificadores. */
export function messageActionEndpoint(channelId: string, messageId: string): string {
	return `/api/v1/channels/${encodeURIComponent(channelId)}/messages/${encodeURIComponent(messageId)}`;
}
