import { normalizePermissions } from '$lib/utils/permissions';
import { parseFactoryJobs, type FactoryJobsResponse } from '$lib/types/factoryJobs';

const DEFAULT_API_URL = 'http://localhost:3000';
const DEFAULT_TIMEOUT_MS = 5000;
const JSON_HEADERS = {
	'content-type': 'application/json; charset=utf-8',
	'cache-control': 'no-store'
};

type FactoryRouteEvent = {
	request: Request;
};

type FactoryConfig = {
	apiUrl: string;
	hubUrl: string;
	hubToken: string;
	timeoutMs: number;
};

type UpstreamJson = {
	status: number;
	ok: boolean;
	json: unknown;
	hasParseError: boolean;
};

class UpstreamTimeoutError extends Error {
	constructor() {
		super('upstream timeout');
		this.name = 'UpstreamTimeoutError';
	}
}

class RequestAbortedError extends Error {
	constructor() {
		super('request aborted');
		this.name = 'RequestAbortedError';
	}
}

function jsonResponse(status: number, body: unknown): Response {
	return Response.json(body, { status, headers: JSON_HEADERS });
}

function errorResponse(status: number, error: string): Response {
	return jsonResponse(status, { error });
}

function readTimeout(value = ''): number {
	const parsed = Number(value);
	return Number.isSafeInteger(parsed) && parsed > 0 ? parsed : DEFAULT_TIMEOUT_MS;
}

function firstNonEmpty(...values: Array<string | undefined>): string | undefined {
	return values.find((value) => typeof value === 'string' && value.trim().length > 0);
}

function readConfig(): FactoryConfig {
	const environment = process.env;
	const apiUrl = (
		firstNonEmpty(environment.FLORA_FACTORY__API_URL, environment.FLORA_API_BASE_URL) ??
		DEFAULT_API_URL
	)
		.trim()
		.replace(/\/+$/, '');
	const hubUrl = (environment.FLORA_FACTORY__HUB_URL ?? '').trim().replace(/\/+$/, '');
	const hubToken = (environment.FLORA_FACTORY__HUB_TOKEN ?? '').trim();
	return {
		apiUrl,
		hubUrl,
		hubToken,
		timeoutMs: readTimeout(environment.FLORA_FACTORY__TIMEOUT_MS)
	};
}

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function raceWithAbort<T>(
	promise: Promise<T>,
	signal: AbortSignal,
	makeError: () => Error
): Promise<T> {
	if (signal.aborted) return Promise.reject(makeError());
	return new Promise((resolve, reject) => {
		const onAbort = () => reject(makeError());
		signal.addEventListener('abort', onAbort, { once: true });
		const settle = async () => {
			try {
				resolve(await promise);
			} catch (error) {
				reject(error instanceof Error ? error : new Error(String(error)));
			} finally {
				signal.removeEventListener('abort', onAbort);
			}
		};
		void settle();
	});
}

async function fetchJsonWithTimeout(
	url: string,
	init: RequestInit,
	timeoutMs: number,
	externalSignal: AbortSignal
): Promise<UpstreamJson> {
	const controller = new AbortController();
	let hasTimedOut = false;
	const timer = setTimeout(() => {
		hasTimedOut = true;
		controller.abort();
	}, timeoutMs);
	const onExternalAbort = () => controller.abort();
	externalSignal.addEventListener('abort', onExternalAbort, { once: true });
	const abortError = () => (hasTimedOut ? new UpstreamTimeoutError() : new RequestAbortedError());
	try {
		if (externalSignal.aborted) throw new RequestAbortedError();
		const response = await raceWithAbort(
			fetch(url, { ...init, signal: controller.signal }),
			controller.signal,
			abortError
		);
		if (!response.ok) {
			return { status: response.status, ok: false, json: null, hasParseError: false };
		}
		const text = await raceWithAbort(response.text(), controller.signal, abortError);
		let json: unknown = null;
		let hasParseError = false;
		try {
			json = text ? (JSON.parse(text) as unknown) : null;
		} catch {
			hasParseError = true;
		}
		return { status: response.status, ok: true, json, hasParseError };
	} catch (error) {
		if (error instanceof UpstreamTimeoutError || error instanceof RequestAbortedError) throw error;
		if (controller.signal.aborted) throw abortError();
		throw error;
	} finally {
		clearTimeout(timer);
		externalSignal.removeEventListener('abort', onExternalAbort);
	}
}

function upstreamFailureResponse(error: unknown): Response {
	return error instanceof UpstreamTimeoutError
		? errorResponse(504, 'factory_timeout')
		: errorResponse(503, 'factory_unavailable');
}

function hasFactoryPermission(rawBody: unknown): boolean {
	if (!isRecord(rawBody)) return false;
	const permissions = normalizePermissions(rawBody.permissions);
	return permissions.includes('*') || permissions.includes('factory:read');
}

export async function GET({ request }: FactoryRouteEvent): Promise<Response> {
	const authHeader = request.headers.get('authorization')?.trim() ?? '';
	if (!/^Bearer\s+\S+$/i.test(authHeader)) {
		return errorResponse(401, 'unauthorized');
	}

	const config = readConfig();
	if (!config.hubUrl || !config.hubToken) {
		return errorResponse(503, 'factory_unavailable');
	}

	let sessionResult: UpstreamJson;
	try {
		sessionResult = await fetchJsonWithTimeout(
			`${config.apiUrl}/api/v1/roles/me`,
			{ headers: { Authorization: authHeader, Accept: 'application/json' } },
			config.timeoutMs,
			request.signal
		);
	} catch (error) {
		return upstreamFailureResponse(error);
	}

	if (sessionResult.status === 401) return errorResponse(401, 'unauthorized');
	if (sessionResult.status === 403) return errorResponse(403, 'forbidden');
	if (!sessionResult.ok) return errorResponse(503, 'factory_unavailable');
	if (sessionResult.hasParseError) return errorResponse(503, 'factory_unavailable');
	if (!hasFactoryPermission(sessionResult.json)) return errorResponse(403, 'forbidden');

	let hubResult: UpstreamJson;
	try {
		hubResult = await fetchJsonWithTimeout(
			`${config.hubUrl}/factory/jobs`,
			{ headers: { Authorization: `Bearer ${config.hubToken}`, Accept: 'application/json' } },
			config.timeoutMs,
			request.signal
		);
	} catch (error) {
		return upstreamFailureResponse(error);
	}

	if (!hubResult.ok) return errorResponse(503, 'factory_unavailable');
	if (hubResult.hasParseError) return errorResponse(502, 'factory_invalid_response');

	let envelope: FactoryJobsResponse;
	try {
		envelope = parseFactoryJobs(hubResult.json);
	} catch {
		return errorResponse(502, 'factory_invalid_response');
	}

	return jsonResponse(200, envelope);
}
