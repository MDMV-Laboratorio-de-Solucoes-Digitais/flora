import type { TranslationKey } from '$lib/i18n';
import {
	FACTORY_QUEUES,
	type ChecklistResult,
	type FactoryChecklistCriterion,
	type FactoryJobItem,
	type FactoryQueue,
	type FactoryJobsResponse
} from '$lib/types/factoryJobs';

export type FactoryQueueMeta = {
	queue: FactoryQueue;
	labelKey: TranslationKey;
	hintKey: TranslationKey;
	risk: number;
};

/** Display order matches the hub docs and the operator's triage flow. */
export const FACTORY_QUEUE_META: readonly FactoryQueueMeta[] = [
	{
		queue: 'running',
		labelKey: 'factory.queue.running',
		hintKey: 'factory.queue.runningHint',
		risk: 2
	},
	{
		queue: 'awaiting_approval',
		labelKey: 'factory.queue.awaitingApproval',
		hintKey: 'factory.queue.awaitingApprovalHint',
		risk: 1
	},
	{
		queue: 'needs_attention',
		labelKey: 'factory.queue.needsAttention',
		hintKey: 'factory.queue.needsAttentionHint',
		risk: 0
	},
	{
		queue: 'ready_for_delivery',
		labelKey: 'factory.queue.readyForDelivery',
		hintKey: 'factory.queue.readyForDeliveryHint',
		risk: 3
	}
];

export const FACTORY_QUEUE_LABELS: Readonly<Record<FactoryQueue, TranslationKey>> = {
	running: 'factory.queue.running',
	awaiting_approval: 'factory.queue.awaitingApproval',
	needs_attention: 'factory.queue.needsAttention',
	ready_for_delivery: 'factory.queue.readyForDelivery'
};

export const CHECKLIST_RESULT_LABELS: Readonly<Record<ChecklistResult, TranslationKey>> = {
	pass: 'factory.result.pass',
	fail: 'factory.result.fail',
	unknown: 'factory.result.unknown',
	na: 'factory.result.na'
};

export const FACTORY_MEDIA_NA_LINE = 'N/A — sem superfície de usuário';
export const NA_ALLOWED_CHECKLIST_IDS: ReadonlySet<string> = new Set(['media', 'mdmv-identity']);

export type FactoryViewMode = 'table' | 'board';

export type FactoryViewPreference = {
	view: FactoryViewMode;
	queue: 'all' | FactoryQueue;
	state: string;
	query: string;
	selectedId: string | null;
	page: number;
};

export type FactoryItemFilters = Pick<FactoryViewPreference, 'queue' | 'state' | 'query'>;

export const DEFAULT_FACTORY_VIEW: FactoryViewPreference = {
	view: 'table',
	queue: 'all',
	state: '',
	query: '',
	selectedId: null,
	page: 1
};

export const FACTORY_PAGE_SIZE = 25;

function queueRisk(queue: FactoryQueue): number {
	return FACTORY_QUEUE_META.find((meta) => meta.queue === queue)?.risk ?? 99;
}

function padTwo(part: number): string {
	return String(part).padStart(2, '0');
}

function timestampMs(value: string | null): number {
	if (!value) return Infinity;
	const parsed = Date.parse(value);
	return Number.isNaN(parsed) ? Infinity : parsed;
}

/** Unknown/incomplete items are always labelled and sorted with the highest risk. */
export function isItemUnknown(item: FactoryJobItem): boolean {
	return item.state_at === null || item.state.trim() === '' || /^unknown/i.test(item.state);
}

export function isItemStale(item: FactoryJobItem): boolean {
	return item.stale || /^stale/i.test(item.state);
}

/** A checklist is approvable only when present and every criterion passes or is explicitly N/A. */
export function isChecklistApprovable(checklist: readonly FactoryChecklistCriterion[]): boolean {
	return (
		checklist.length > 0 &&
		checklist.every(
			(criterion) =>
				criterion.result === 'pass' ||
				(criterion.result === 'na' && NA_ALLOWED_CHECKLIST_IDS.has(criterion.id))
		)
	);
}

export function isItemApprovable(item: FactoryJobItem): boolean {
	return isChecklistApprovable(item.checklist);
}

export function displayChecklistLabel(criterion: FactoryChecklistCriterion): string {
	return criterion.id === 'media' && criterion.result === 'na'
		? FACTORY_MEDIA_NA_LINE
		: criterion.label;
}

/** Deterministic order: risk → age (older first) → id. */
export function orderFactoryItems(items: readonly FactoryJobItem[]): FactoryJobItem[] {
	return [...items].toSorted((left, right) => {
		const leftRisk = Math.min(
			queueRisk(left.queue),
			isItemUnknown(left) || isItemStale(left) ? 0 : 9
		);
		const rightRisk = Math.min(
			queueRisk(right.queue),
			isItemUnknown(right) || isItemStale(right) ? 0 : 9
		);
		if (leftRisk !== rightRisk) return leftRisk - rightRisk;
		const leftTime = timestampMs(left.state_at);
		const rightTime = timestampMs(right.state_at);
		return leftTime === rightTime ? left.id.localeCompare(right.id) : leftTime - rightTime;
	});
}

export function filterFactoryItems(
	items: readonly FactoryJobItem[],
	filters: FactoryItemFilters
): FactoryJobItem[] {
	const query = filters.query.trim().toLowerCase();
	return items.filter((item) => {
		if (filters.queue !== 'all' && item.queue !== filters.queue) return false;
		if (filters.state && item.state !== filters.state) return false;
		if (!query) return true;
		const haystack = [item.id, item.state, item.owner ?? '', item.queue, item.state_source]
			.join(' ')
			.toLowerCase();
		return haystack.includes(query);
	});
}

export function countItemsByQueue(items: readonly FactoryJobItem[]): Record<FactoryQueue, number> {
	const counts = {} as Record<FactoryQueue, number>;
	for (const queue of FACTORY_QUEUES) counts[queue] = 0;
	for (const item of items) counts[item.queue] += 1;
	return counts;
}

export function factoryStates(items: readonly FactoryJobItem[]): string[] {
	return [...new Set(items.map((item) => item.state).filter(Boolean))].toSorted((a, b) =>
		a.localeCompare(b)
	);
}

/** Deterministic UTC timestamp for display; unknown/invalid values never look green. */
export function formatFactoryTimestamp(value: string | null): string {
	if (!value) return 'Desconhecido';
	const date = new Date(value);
	return Number.isNaN(date.getTime())
		? 'Desconhecido'
		: `${padTwo(date.getUTCDate())}/${padTwo(date.getUTCMonth() + 1)}/${date.getUTCFullYear()} ` +
				`${padTwo(date.getUTCHours())}:${padTwo(date.getUTCMinutes())} UTC`;
}

export function formatFactoryAge(value: string | null, nowIso: string): string {
	if (!value) return 'Desconhecido';
	const then = Date.parse(value);
	const now = Date.parse(nowIso);
	if (Number.isNaN(then) || Number.isNaN(now)) return 'Desconhecido';
	const minutes = Math.max(0, Math.floor((now - then) / 60_000));
	if (minutes < 1) return 'agora';
	if (minutes < 60) return `há ${minutes} min`;
	const hours = Math.floor(minutes / 60);
	if (hours < 24) return `há ${hours} h`;
	const days = Math.floor(hours / 24);
	return `há ${days} d`;
}

/** Only http(s) and root-relative links are rendered as clickable anchors. */
export function safeExternalHref(value: string | null): string | null {
	if (!value) return null;
	const trimmed = value.trim();
	if (trimmed.startsWith('/') && !trimmed.startsWith('//')) return trimmed;
	if (/^https?:\/\//i.test(trimmed)) return trimmed;
	return null;
}

type SearchParametersLike = { get(name: string): string | null };

export function parseFactoryView(input: SearchParametersLike | string): FactoryViewPreference {
	const parameters: SearchParametersLike =
		typeof input === 'string' ? new URLSearchParams(input) : input;
	const view = parameters.get('view') === 'board' ? 'board' : 'table';
	const queueValue = parameters.get('queue');
	const queue: 'all' | FactoryQueue =
		queueValue && (FACTORY_QUEUES as readonly string[]).includes(queueValue)
			? (queueValue as FactoryQueue)
			: 'all';
	const pageValue = Number(parameters.get('page') ?? '1');
	return {
		view,
		queue,
		state: parameters.get('state')?.trim() ?? '',
		query: parameters.get('q') ?? '',
		selectedId: parameters.get('item')?.trim() || null,
		page: Number.isSafeInteger(pageValue) && pageValue > 0 ? pageValue : 1
	};
}

export function serializeFactoryView(view: FactoryViewPreference): string {
	const parameters = new URLSearchParams();
	if (view.view === 'board') parameters.set('view', 'board');
	if (view.queue !== 'all') parameters.set('queue', view.queue);
	if (view.state) parameters.set('state', view.state);
	if (view.query.trim()) parameters.set('q', view.query.trim());
	if (view.selectedId) parameters.set('item', view.selectedId);
	if (view.page > 1) parameters.set('page', String(view.page));
	return parameters.toString();
}

export function paginateFactoryItems(
	items: readonly FactoryJobItem[],
	page: number,
	pageSize = FACTORY_PAGE_SIZE
): { items: FactoryJobItem[]; page: number; pageCount: number } {
	const pageCount = Math.max(1, Math.ceil(items.length / pageSize));
	const current = Math.min(Math.max(page, 1), pageCount);
	const start = (current - 1) * pageSize;
	return { items: items.slice(start, start + pageSize), page: current, pageCount };
}

export function hasResponseErrors(response: FactoryJobsResponse): boolean {
	return response.errors.length > 0;
}
