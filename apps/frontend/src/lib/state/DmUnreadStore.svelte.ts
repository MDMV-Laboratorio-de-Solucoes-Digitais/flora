import { fetchDmUnreadCount } from '../api/dms';

type ConversationUnread = { unreadCount: number };

export class DmUnreadStore {
	private sequence = 0;
	count = $state(0);

	setFromConversations(conversations: ConversationUnread[]) {
		this.sequence += 1;
		this.count = conversations.reduce((total, item) => total + item.unreadCount, 0);
	}

	async refresh(fetcher: () => Promise<number> = fetchDmUnreadCount): Promise<boolean> {
		const sequence = ++this.sequence;
		try {
			const count = await fetcher();
			if (sequence !== this.sequence) return false;
			this.count = Math.max(0, count);
			return true;
		} catch {
			return false;
		}
	}

	clear() {
		this.sequence += 1;
		this.count = 0;
	}
}

export const dmUnreadStore = new DmUnreadStore();
