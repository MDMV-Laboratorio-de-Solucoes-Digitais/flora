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

class UpstreamTimeoutError extends Error {
	constructor() {
		super('upstream timeout');
		this.name = 'UpstreamTimeoutError';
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

function readConfig(): FactoryConfig {
	const environment = process.env;
	const apiUrl = (
		environment.FLORA_FACTORY__API_URL ??
		environment.FLORA_API_BASE_URL ??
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

async function fetchWithTimeout(
	url: string,
	init: RequestInit,
	timeoutMs: number
): Promise<Response> {
	const controller = new AbortController();
	const timer = setTimeout(() => controller.abort(), timeoutMs);
	try {
		return await fetch(url, { ...init, signal: controller.signal });
	} catch (error) {
		if (controller.signal.aborted) throw new UpstreamTimeoutError();
		throw error;
	} finally {
		clearTimeout(timer);
	}
}

function hasFactoryPermission(rawBody: unknown): boolean {
	if (!isRecord(rawBody)) return false;
	const permissions = normalizePermissions(rawBody.permissions);
	return permissions.includes('*') || permissions.includes('org:admin');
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

	let sessionResponse: Response;
	try {
		sessionResponse = await fetchWithTimeout(
			`${config.apiUrl}/api/v1/roles/me`,
			{ headers: { Authorization: authHeader, Accept: 'application/json' } },
			config.timeoutMs
		);
	} catch (error) {
		return error instanceof UpstreamTimeoutError
			? errorResponse(504, 'factory_timeout')
			: errorResponse(503, 'factory_unavailable');
	}

	if (sessionResponse.status === 401) return errorResponse(401, 'unauthorized');
	if (sessionResponse.status === 403) return errorResponse(403, 'forbidden');
	if (!sessionResponse.ok) return errorResponse(503, 'factory_unavailable');

	let sessionBody: unknown;
	try {
		sessionBody = await sessionResponse.json();
	} catch {
		return errorResponse(503, 'factory_unavailable');
	}
	if (!hasFactoryPermission(sessionBody)) return errorResponse(403, 'forbidden');

	let hubResponse: Response;
	try {
		hubResponse = await fetchWithTimeout(
			`${config.hubUrl}/factory/jobs`,
			{ headers: { Authorization: `Bearer ${config.hubToken}`, Accept: 'application/json' } },
			config.timeoutMs
		);
	} catch (error) {
		return error instanceof UpstreamTimeoutError
			? errorResponse(504, 'factory_timeout')
			: errorResponse(503, 'factory_unavailable');
	}

	if (!hubResponse.ok) return errorResponse(503, 'factory_unavailable');

	let hubPayload: unknown;
	try {
		hubPayload = await hubResponse.json();
	} catch {
		return errorResponse(502, 'factory_invalid_response');
	}

	let envelope: FactoryJobsResponse;
	try {
		envelope = parseFactoryJobs(hubPayload);
	} catch {
		return errorResponse(502, 'factory_invalid_response');
	}

	return jsonResponse(200, envelope);
}
