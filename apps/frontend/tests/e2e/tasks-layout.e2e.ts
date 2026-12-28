import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import path from 'node:path';
import AxeBuilder from '@axe-core/playwright';
import { t } from '../../src/lib/i18n';
import { WCAG_22_AA_TAGS, summarizeWcagAudit } from '../../src/lib/utils/a11yAudit';

const ACME_ID = '11111111-1111-1111-1111-111111111111';
const WORKSPACE_ID = '88888888-8888-8888-8888-888888888888';
const REPO_ROOT = path.resolve(import.meta.dirname, '../../../..');
const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR?.trim() ?? '';
const SHOT_NAME = process.env.E2E_TASKS_SHOT?.trim() || 'tasks-layout.png';

const tasksFixture = [
	{
		id: '77777777-1111-4111-8111-111111111111',
		workspace_id: WORKSPACE_ID,
		title: 'Revisar proposta do projeto exemplo',
		description:
			'Conferir os anexos da proposta, os prazos de entrega e a lista de responsáveis antes de enviar para revisão.',
		status: 'Todo',
		assignee_id: '33333333-3333-3333-3333-333333333333',
		assignee_name: 'Pessoa Alfa',
		created_at: '2026-12-28T12:00:00Z'
	},
	{
		id: '77777777-2222-4222-8222-222222222222',
		workspace_id: WORKSPACE_ID,
		title: 'Implementar exportação CSV das tarefas',
		description: 'Garantir cabeçalhos, escape de vírgulas e teste de regressão.',
		status: 'InProgress',
		assignee_id: '44444444-4444-4444-8444-444444444444',
		assignee_name: 'Pessoa Beta',
		created_at: '2026-12-28T12:05:00Z'
	},
	{
		id: '77777777-3333-4333-8333-333333333333',
		workspace_id: WORKSPACE_ID,
		title: 'Validar auditoria WCAG do quadro',
		description: 'Executar axe no quadro e conferir navegação por teclado.',
		status: 'Done',
		assignee_id: '33333333-3333-3333-3333-333333333333',
		assignee_name: 'Pessoa Alfa',
		created_at: '2026-12-28T12:10:00Z'
	}
];

function reseedAliceSession(): void {
	execFileSync(
		'psql',
		[
			'-v',
			'ON_ERROR_STOP=1',
			'-h',
			'127.0.0.1',
			'-U',
			'postgres',
			'-d',
			'flora',
			'-f',
			path.resolve(REPO_ROOT, 'scripts/dev-smoke-session.sql')
		],
		{ env: { ...process.env, PGPASSWORD: process.env.PGPASSWORD ?? 'postgres' }, stdio: 'pipe' }
	);
}

async function mockTasksApi(page: Page): Promise<void> {
	await page.addInitScript(() => {
		class StubWebSocket extends EventTarget {
			static OPEN = 1;
			static CLOSED = 3;
			readyState = 1;
			constructor(url: string) {
				super();
				void url;
				queueMicrotask(() => this.dispatchEvent(new Event('open')));
			}
			send() {}
			close() {
				this.readyState = 3;
				this.dispatchEvent(new Event('close'));
			}
		}
		Object.defineProperty(globalThis, 'WebSocket', {
			value: StubWebSocket,
			configurable: true
		});
	});
	await page.route('**/api/**', async (route) => {
		const url = new URL(route.request().url());
		const reply = async (body: unknown) => {
			await route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify(body)
			});
		};
		if (url.pathname === '/api/v1/roles/me') {
			await reply({ role_id: 'r-admin', role_name: 'Admin', permissions: ['*'] });
			return;
		}
		if (url.pathname === '/api/v1/workspaces') {
			await reply([{ id: WORKSPACE_ID, name: 'Main Workspace' }]);
			return;
		}
		if (url.pathname === '/api/v1/tasks') {
			await reply(tasksFixture);
			return;
		}
		if (url.pathname === '/api/v1/roles/members') {
			await reply([]);
			return;
		}
		if (url.pathname === '/api/v1/dms/unread-count') {
			await reply({ unread_count: 0 });
			return;
		}
		if (url.pathname === '/api/v1/notifications') {
			await reply([]);
			return;
		}
		await reply({});
	});
}

async function mergeStoredAuth(page: Page, patch: Record<string, unknown>): Promise<void> {
	await page.evaluate((patchJson) => {
		const raw = localStorage.getItem('flora.auth.v1');
		if (!raw) throw new Error('flora.auth.v1 ausente no storageState');
		const auth = JSON.parse(raw) as Record<string, unknown>;
		Object.assign(auth, JSON.parse(patchJson) as Record<string, unknown>);
		localStorage.setItem('flora.auth.v1', JSON.stringify(auth));
	}, JSON.stringify(patch));
}

async function capture(page: Page, filename: string): Promise<void> {
	if (!SCREENSHOT_DIR) return;
	mkdirSync(SCREENSHOT_DIR, { recursive: true });
	await page.screenshot({ path: path.join(SCREENSHOT_DIR, filename), fullPage: true });
}

test.describe('tasks page layout (R5 regression)', () => {
	test.use({ viewport: { width: 1400, height: 900 } });

	test('three columns fit inside full-width board and creation panel stacks above', async ({
		page
	}) => {
		test.setTimeout(120_000);
		reseedAliceSession();
		await mockTasksApi(page);
		await page.goto('/login');
		await mergeStoredAuth(page, { organizationId: ACME_ID });
		await page.goto('/tasks');

		await expect(page.getByRole('heading', { name: t['tasks.title'], level: 1 })).toBeVisible();
		await expect(page.getByText('Revisar proposta do projeto exemplo')).toBeVisible();
		await expect(page.locator('#task-board')).toBeVisible();
		await capture(page, SHOT_NAME);

		const metrics = await page.evaluate(() => {
			const board = document.querySelector<HTMLElement>('#task-board');
			if (!board) throw new Error('#task-board ausente');
			const boardRect = board.getBoundingClientRect();
			const columns = [...board.querySelectorAll<HTMLElement>('[role="region"]')].map((element) => {
				const rect = element.getBoundingClientRect();
				return {
					left: Math.round(rect.left),
					right: Math.round(rect.right),
					width: Math.round(rect.width)
				};
			});
			const create = document.querySelector<HTMLElement>('[data-testid="task-create-panel"]');
			const boardPanel = board.closest<HTMLElement>('[data-testid="task-board-panel"]');
			return {
				boardLeft: Math.round(boardRect.left),
				boardRight: Math.round(boardRect.right),
				boardClientWidth: board.clientWidth,
				boardScrollWidth: board.scrollWidth,
				columns,
				createBottom: create ? Math.round(create.getBoundingClientRect().bottom) : null,
				boardPanelTop: boardPanel ? Math.round(boardPanel.getBoundingClientRect().top) : null,
				docClientWidth: document.documentElement.clientWidth,
				docScrollWidth: document.documentElement.scrollWidth
			};
		});

		expect(metrics.columns).toHaveLength(3);
		expect(metrics.boardScrollWidth).toBeLessThanOrEqual(metrics.boardClientWidth + 1);
		for (const column of metrics.columns) {
			expect(column.left).toBeGreaterThanOrEqual(metrics.boardLeft - 1);
			expect(column.right).toBeLessThanOrEqual(metrics.boardRight + 1);
			expect(column.width).toBeGreaterThanOrEqual(240);
		}
		expect(metrics.docScrollWidth).toBeLessThanOrEqual(metrics.docClientWidth + 1);
		expect(metrics.createBottom).not.toBeNull();
		expect(metrics.boardPanelTop).not.toBeNull();
		expect(metrics.createBottom!).toBeLessThanOrEqual(metrics.boardPanelTop! + 1);

		const axe = await new AxeBuilder({ page }).withTags([...WCAG_22_AA_TAGS]).analyze();
		const { findings, summary } = summarizeWcagAudit('/tasks (layout)', axe.violations);
		process.stdout.write(`${summary}\n`);
		expect(findings, summary).toEqual([]);

		const viewportMetrics = async (width: number, height: number) => {
			await page.setViewportSize({ width, height });
			return page.evaluate(() => ({
				docClientWidth: document.documentElement.clientWidth,
				docScrollWidth: document.documentElement.scrollWidth,
				boardClientWidth: document.querySelector<HTMLElement>('#task-board')?.clientWidth ?? 0,
				boardScrollWidth: document.querySelector<HTMLElement>('#task-board')?.scrollWidth ?? 0
			}));
		};

		const mid = await viewportMetrics(1280, 800);
		expect(mid.docScrollWidth).toBeLessThanOrEqual(mid.docClientWidth + 1);
		expect(mid.boardScrollWidth).toBeLessThanOrEqual(mid.boardClientWidth + 1);

		const tablet = await viewportMetrics(1024, 768);
		expect(tablet.docScrollWidth).toBeLessThanOrEqual(tablet.docClientWidth + 1);
		expect(tablet.boardScrollWidth).toBeGreaterThan(tablet.boardClientWidth);

		const narrow = await viewportMetrics(900, 700);
		expect(narrow.docScrollWidth).toBeLessThanOrEqual(narrow.docClientWidth + 1);
		expect(narrow.boardScrollWidth).toBeGreaterThan(narrow.boardClientWidth);
	});
});
