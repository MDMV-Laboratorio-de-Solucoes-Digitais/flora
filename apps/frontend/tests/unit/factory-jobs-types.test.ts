import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { FactoryJobsParseError, parseFactoryJobs } from '$lib/types/factoryJobs';

function fixture(name: string): unknown {
	return JSON.parse(
		readFileSync(new URL(`../fixtures/factory-jobs/${name}.json`, import.meta.url), 'utf8')
	) as unknown;
}

describe('factory-jobs/1 types', () => {
	it('parses the valid fixture and drops unknown/sensitive fields', () => {
		const parsed = parseFactoryJobs(fixture('ok'));
		expect(parsed.schema).toBe('factory-jobs/1');
		expect(parsed.queues).toEqual({
			running: 2,
			awaiting_approval: 1,
			needs_attention: 1,
			ready_for_delivery: 1
		});
		expect(parsed.items).toHaveLength(5);
		expect(JSON.stringify(parsed)).not.toContain('secret-token-should-not-leak');
		expect(JSON.stringify(parsed)).not.toContain('private note must not leak');
		const approval = parsed.items.find((item) => item.id === 'approve-1');
		expect(approval?.checklist).toHaveLength(6);
		expect(approval?.checklist.find((entry) => entry.id === 'media')?.label).toBe(
			'N/A — sem superfície de usuário'
		);
		expect(approval?.media[0]?.alt).toBe('Prévia azul da entrega');
	});

	it('tolerates missing timestamps/links as unknown values', () => {
		const parsed = parseFactoryJobs(fixture('stale'));
		const stale = parsed.items.find((item) => item.id === 'stale-1');
		expect(stale?.state_at).toBeNull();
		expect(stale?.links).toEqual({ pr: null, validation: null });
		expect(stale?.checklist).toEqual([]);
		expect(parsed.errors).toHaveLength(1);
	});

	it('rejects an unsupported schema', () => {
		expect(() => parseFactoryJobs(fixture('error'))).toThrow(FactoryJobsParseError);
	});

	it('rejects malformed top-level payloads', () => {
		expect(() => parseFactoryJobs(null)).toThrow(FactoryJobsParseError);
		expect(() => parseFactoryJobs({ schema: 'factory-jobs/1' })).toThrow(FactoryJobsParseError);
	});
});
