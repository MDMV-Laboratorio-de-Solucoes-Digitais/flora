/** Canonical queues from the hub contract `factory-jobs/1`. */
export const FACTORY_QUEUES = [
	'running',
	'awaiting_approval',
	'needs_attention',
	'ready_for_delivery'
] as const;

export type FactoryQueue = (typeof FACTORY_QUEUES)[number];

export type ChecklistResult = 'pass' | 'fail' | 'unknown' | 'na';

export type FactoryChecklistCriterion = {
	id: string;
	label: string;
	result: ChecklistResult;
	anchor: string | null;
};

export type FactoryMediaAsset = {
	url: string;
	alt: string;
	caption: string;
};

export type FactoryJobLinks = {
	pr: string | null;
	validation: string | null;
};

export type FactoryJobItem = {
	id: string;
	queue: FactoryQueue;
	state: string;
	state_source: string;
	state_at: string | null;
	owner: string | null;
	stale: boolean;
	links: FactoryJobLinks;
	checklist: FactoryChecklistCriterion[];
	media: FactoryMediaAsset[];
};

export type FactoryJobError = {
	queue: string;
	source: string;
	at: string;
	message: string;
};

export type FactoryJobsResponse = {
	schema: 'factory-jobs/1';
	generated_at: string;
	queues: Record<FactoryQueue, number>;
	items: FactoryJobItem[];
	errors: FactoryJobError[];
};

export class FactoryJobsParseError extends Error {
	constructor(message: string) {
		super(message);
		this.name = 'FactoryJobsParseError';
	}
}

type UnknownRecord = Record<string, unknown>;

function isRecord(value: unknown): value is UnknownRecord {
	return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isFactoryQueue(value: unknown): value is FactoryQueue {
	return typeof value === 'string' && (FACTORY_QUEUES as readonly string[]).includes(value);
}

function nonEmptyString(value: unknown): string | null {
	return typeof value === 'string' && value.trim().length > 0 ? value.trim() : null;
}

function nullableString(value: unknown): string | null {
	return nonEmptyString(value);
}

function parseTimestamp(value: unknown): string | null {
	const text = nonEmptyString(value);
	return text && !Number.isNaN(Date.parse(text)) ? text : null;
}

function isSafeMediaUrl(url: string): boolean {
	return (
		/^https?:\/\//i.test(url) ||
		(url.startsWith('/') && !url.startsWith('//')) ||
		/^data:image\//i.test(url)
	);
}

const CHECKLIST_RESULTS = new Set<ChecklistResult>(['pass', 'fail', 'unknown', 'na']);

function parseChecklistResult(value: unknown): ChecklistResult {
	return typeof value === 'string' && CHECKLIST_RESULTS.has(value as ChecklistResult)
		? (value as ChecklistResult)
		: 'unknown';
}

function parseCriterion(value: unknown): FactoryChecklistCriterion | null {
	if (!isRecord(value)) return null;
	const id = nonEmptyString(value.id);
	const label = nonEmptyString(value.label);
	if (!id || !label) return null;
	return {
		id,
		label,
		result: parseChecklistResult(value.result),
		anchor: nullableString(value.anchor)
	};
}

function parseMedia(value: unknown): FactoryMediaAsset | null {
	if (!isRecord(value)) return null;
	const url = nonEmptyString(value.url);
	const alt = nonEmptyString(value.alt);
	const caption = nonEmptyString(value.caption);
	return url && alt && caption && isSafeMediaUrl(url) ? { url, alt, caption } : null;
}

function parseLinks(value: unknown): FactoryJobLinks {
	if (!isRecord(value)) return { pr: null, validation: null };
	return {
		pr: nullableString(value.pr),
		validation: nullableString(value.validation)
	};
}

function parseItem(value: unknown): FactoryJobItem {
	if (!isRecord(value)) throw new FactoryJobsParseError('item must be an object');
	const id = nonEmptyString(value.id);
	if (!id) throw new FactoryJobsParseError('item id is required');
	if (!isFactoryQueue(value.queue))
		throw new FactoryJobsParseError(`unknown queue: ${String(value.queue)}`);
	const checklist = Array.isArray(value.checklist)
		? value.checklist
				.map((entry) => parseCriterion(entry))
				.filter((entry): entry is FactoryChecklistCriterion => entry !== null)
		: [];
	const media = Array.isArray(value.media)
		? value.media
				.map((entry) => parseMedia(entry))
				.filter((entry): entry is FactoryMediaAsset => entry !== null)
		: [];
	return {
		id,
		queue: value.queue,
		state: nonEmptyString(value.state) ?? 'unknown',
		state_source: nonEmptyString(value.state_source) ?? 'unknown',
		state_at: parseTimestamp(value.state_at),
		owner: nullableString(value.owner),
		stale: value.stale === true,
		links: parseLinks(value.links),
		checklist,
		media
	};
}

function parseError(value: unknown): FactoryJobError | null {
	if (!isRecord(value)) return null;
	const message = nonEmptyString(value.message);
	if (!message) return null;
	return {
		queue: nonEmptyString(value.queue) ?? 'unknown',
		source: nonEmptyString(value.source) ?? 'unknown',
		at: nonEmptyString(value.at) ?? '',
		message: 'Erro reportado pelo hub da fábrica'
	};
}

/** Validates and narrows an in-memory hub payload; unknown extra fields are dropped. */
export function parseFactoryJobs(payload: unknown): FactoryJobsResponse {
	if (!isRecord(payload)) throw new FactoryJobsParseError('payload must be an object');
	if (payload.schema !== 'factory-jobs/1') {
		throw new FactoryJobsParseError(`unsupported schema: ${String(payload.schema)}`);
	}
	const generated_at = nonEmptyString(payload.generated_at);
	if (!generated_at) throw new FactoryJobsParseError('generated_at is required');
	if (!isRecord(payload.queues)) throw new FactoryJobsParseError('queues must be an object');
	const queues = {} as Record<FactoryQueue, number>;
	for (const queue of FACTORY_QUEUES) {
		const count = payload.queues[queue];
		if (typeof count !== 'number' || !Number.isSafeInteger(count) || count < 0) {
			throw new FactoryJobsParseError(`queue count is invalid: ${queue}`);
		}
		queues[queue] = count;
	}
	if (!Array.isArray(payload.items)) throw new FactoryJobsParseError('items must be an array');
	if (payload.errors !== undefined && !Array.isArray(payload.errors)) {
		throw new FactoryJobsParseError('errors must be an array');
	}
	const items = payload.items.map((entry) => parseItem(entry));
	const errors = Array.isArray(payload.errors)
		? payload.errors
				.map((entry) => parseError(entry))
				.filter((entry): entry is FactoryJobError => entry !== null)
		: [];
	return {
		schema: 'factory-jobs/1',
		generated_at,
		queues,
		items,
		errors
	};
}
