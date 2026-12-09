import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { format, t } from '../../src/lib/i18n';
import { WCAG_22_AA_TAGS, summarizeWcagAudit } from '../../src/lib/utils/a11yAudit';

const MAIN_WORKSPACE = '88888888-8888-8888-8888-888888888888';
const ALICE_ID = '22222222-2222-2222-2222-222222222222';
const ACME_ID = '11111111-1111-1111-1111-111111111111';
const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR?.trim() ?? '';
const API_ORIGIN = process.env.E2E_API_ORIGIN ?? 'http://127.0.0.1:3000';

function runSql(sql: string): void {
	execFileSync(
		'psql',
		['-v', 'ON_ERROR_STOP=1', '-h', '127.0.0.1', '-U', 'postgres', '-d', 'flora', '-c', sql],
		{ env: { ...process.env, PGPASSWORD: process.env.PGPASSWORD ?? 'postgres' }, stdio: 'pipe' }
	);
}

async function capture(page: Page, filename: string): Promise<void> {
	if (!SCREENSHOT_DIR) return;
	mkdirSync(SCREENSHOT_DIR, { recursive: true });
	await page.screenshot({ path: path.join(SCREENSHOT_DIR, filename), fullPage: true });
}

async function settleAnimations(page: Page): Promise<void> {
	await page.evaluate(async () => {
		await Promise.allSettled(
			document.getAnimations({ subtree: true }).map((animation) => animation.finished)
		);
		await new Promise<void>((resolve) =>
			requestAnimationFrame(() => requestAnimationFrame(() => resolve()))
		);
	});
}

async function enableDarkMode(page: Page): Promise<void> {
	await page.emulateMedia({ colorScheme: 'dark' });
	await page.evaluate(() => {
		try {
			localStorage.setItem('flora.theme', 'dark');
		} catch {
			// Ignore storage access errors in restricted contexts.
		}
		document.documentElement.classList.add('dark');
	});
	await settleAnimations(page);
}

/** Auditoria WCAG 2.2 AA: registra resumo no log/anotação e falha em caso de violações. */
async function auditAccessibility(page: Page, route: string): Promise<void> {
	// Settle CSS transitions first: sampling mid-transition (e.g. the DM
	// composer submit flipping disabled->enabled over 150ms) measures a
	// transient low-contrast frame, not the settled UI (cycle 164).
	await settleAnimations(page);
	const results = await new AxeBuilder({ page }).withTags([...WCAG_22_AA_TAGS]).analyze();
	const { findings, summary } = summarizeWcagAudit(route, results.violations);
	process.stdout.write(`${summary}\n`);
	test.info().annotations.push({ type: 'wcag-axe', description: summary });
	expect(findings, summary).toEqual([]);
}

test('smoke: select-org -> workspace/channel -> message -> task', async ({ page, browser }) => {
	// 188: headroom for the auto-select failure/multi-org pins (step 1a).
	test.setTimeout(600_000);
	const suffix = crypto.randomUUID().slice(0, 8);
	runSql(
		`DELETE FROM notifications WHERE user_id = '${ALICE_ID}'::uuid; DELETE FROM tasks WHERE organization_id = '${ACME_ID}'::uuid AND title LIKE 'e2e %'; DELETE FROM files WHERE organization_id = '${ACME_ID}'::uuid; DELETE FROM roles WHERE organization_id = '${ACME_ID}'::uuid AND is_builtin = false AND name LIKE 'Auditor E2E %'; DELETE FROM users WHERE email LIKE 'diana.e2e.%@acme.test'; DELETE FROM dm_messages WHERE organization_id = '${ACME_ID}'::uuid; DELETE FROM dm_conversations WHERE organization_id = '${ACME_ID}'::uuid;`
	);

	// 188: an earlier test file navigating an (app) route auto-selects the sole
	// organization and rotates the shared minted jti (revoking its session row).
	// Re-applying the smoke-session upsert reactivates that fixed-jti session so
	// the token in this context is valid again; Alice still has a nil org here.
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
			path.resolve(import.meta.dirname, '../../../../scripts/dev-smoke-session.sql')
		],
		{ env: { ...process.env, PGPASSWORD: process.env.PGPASSWORD ?? 'postgres' }, stdio: 'pipe' }
	);

	// 1. select-org proves the auth state was read on the frontend origin with a
	//    nil organization. Alice belongs to exactly one organization in
	//    dev-seed.sql, so since 188 the page auto-selects it (rotating the
	//    injected jti — never reuse that token) and lands on /tasks click-free.
	await page.goto('/select-org');
	await expect(page).toHaveURL(/\/tasks$/);
	await expect(page.getByRole('heading', { name: t['tasks.title'], level: 1 })).toBeVisible();
	await capture(page, '01-select-org-auto-tasks.png');

	await auditAccessibility(page, '/tasks');

	// 1b. direct messages — sidebar link, navigation, heading, axe, and collapsed accessible name.
	const dmsLink = page.getByRole('link', { name: t['nav.directMessages'] });
	await expect(dmsLink).toBeVisible();
	await expect(dmsLink).toHaveAttribute('href', '/dms');
	await expect(dmsLink).not.toHaveAttribute('aria-label', t['nav.directMessages']);
	await capture(page, '04-dms-sidebar.png');
	await dmsLink.click();
	await expect(page).toHaveURL(/\/dms$/);
	await expect(page.getByRole('heading', { name: t['dms.title'], level: 1 })).toBeVisible();
	await capture(page, '05-dms-page.png');
	await auditAccessibility(page, '/dms');

	// 1c. collapsed sidebar keeps an accessible name and stays navigable.
	await page.getByRole('button', { name: t['nav.closeSidebar'] }).click();
	const collapsedDmsLink = page.getByRole('link', { name: t['nav.directMessages'] });
	await expect(collapsedDmsLink).toBeVisible();
	await expect(collapsedDmsLink).toHaveAttribute('href', '/dms');
	await capture(page, '04b-dms-sidebar-collapsed.png');
	await page.getByRole('link', { name: t['nav.tasks'] }).click();
	await expect(page).toHaveURL(/\/tasks$/);
	await collapsedDmsLink.click();
	await expect(page).toHaveURL(/\/dms$/);
	const openSidebar = page.getByRole('button', { name: t['nav.openSidebar'] });
	await expect(openSidebar).toBeVisible();
	await openSidebar.click();

	// 2. workspace/channel — one selection only (the jti was rotated above).
	await page.goto('/channels');
	await expect(page).toHaveTitle('Canais · Flora');
	await expect(page.getByRole('heading', { name: t['channels.title'], level: 1 })).toBeVisible();
	await page.getByLabel(t['channels.workspace']).selectOption(MAIN_WORKSPACE);

	await auditAccessibility(page, '/channels');
	await expect(page.getByRole('button', { name: '# general' })).toBeVisible();
	await page.getByRole('button', { name: '# general' }).click();
	await expect(page.getByRole('heading', { name: '# general', level: 2 })).toBeVisible();

	// 3. message — REST upsert is sufficient; WS with a lean backend is NV.
	await expect(page.getByText(/Welcome to Acme Corporation/)).toBeVisible();
	await expect(page.getByText('Alice Admin', { exact: true }).first()).toBeVisible();
	await expect(page.getByText('Bob Builder', { exact: true }).first()).toBeVisible();
	await expect(page.getByText('Usuário 22222222')).toHaveCount(0);
	const message = `e2e smoke ${suffix}`;
	await page.locator('textarea').fill(message);
	await page.getByRole('button', { name: t['chat.send'] }).click();
	await expect(page.getByText(message)).toBeVisible();
	await expect(page.getByText('Usuário 22222222')).toHaveCount(0);
	await capture(page, '03-channels-chat.png');

	// 3b. own-message actions — inline edit and delete go through the real endpoints.
	const messageRow = page.locator('[data-message-id]', { hasText: message });
	await messageRow.getByRole('button', { name: t['chat.edit'] }).click();
	await messageRow.locator('textarea').fill(`${message} editada`);
	await messageRow.getByRole('button', { name: t['chat.save'] }).click();
	await expect(page.getByText(`${message} editada`)).toBeVisible();
	await expect(messageRow.getByText(t['chat.edited'], { exact: true })).toBeVisible();
	await expect(page.getByRole('status').filter({ hasText: t['chat.savedMessage'] })).toBeVisible();

	const bobMessageRow = page.locator('[data-message-id]', { hasText: 'Bob Builder' }).first();
	await expect(bobMessageRow).toBeVisible();
	await expect(bobMessageRow.getByRole('button', { name: t['chat.edit'] })).toHaveCount(0);
	await messageRow.getByRole('button', { name: t['chat.delete'] }).click();
	await messageRow.getByRole('button', { name: t['chat.deleteConfirm'] }).click();
	await expect(page.getByText(`${message} editada`)).toHaveCount(0);
	await expect(
		page.getByRole('status').filter({ hasText: t['chat.deletedMessage'] })
	).toBeVisible();

	// 4. task — collaborative workspace board: teammate tasks visible, unassigned persistence,
	//    accessible non-drag status transition (WCAG 2.2 SC 2.5.7), reassignment, filter & delete.
	await page.goto('/tasks');
	await expect(page).toHaveTitle('Tarefas · Flora');
	const todo = page.getByRole('region', { name: `${t['kanban.column']} ${t['kanban.todo']}` });
	const inProgress = page.getByRole('region', {
		name: `${t['kanban.column']} ${t['kanban.inProgress']}`
	});
	await expect(inProgress.getByText('Set up CI/CD pipeline', { exact: true })).toBeVisible();
	await expect(todo.getByText('Design new dashboard UI', { exact: true })).toBeVisible();

	const create = page.getByRole('button', { name: t['tasks.create'] });
	await expect(create).toBeDisabled();
	const title = `e2e task ${suffix}`;
	const description = `e2e description ${suffix}`;
	await page.getByLabel(t['tasks.titleLabel']).fill(title);
	await expect(create).toBeEnabled();
	await page.getByLabel(t['tasks.descriptionLabel']).fill(description);
	await create.click();
	await expect(page.getByText(format('tasks.created', { title }))).toBeVisible();
	await expect(todo.getByText(title, { exact: true })).toBeVisible();
	await expect(todo.getByText(description, { exact: true })).toBeVisible();
	await capture(page, '02-tasks-board.png');

	// 4b. Unassigned task persists across reload, then reassign, non-drag status move, filter & delete.
	const collabTitle = `e2e collab ${suffix}`;
	await page.getByLabel(t['tasks.assignToMe']).uncheck();
	await page.getByLabel(t['tasks.titleLabel']).fill(collabTitle);
	await create.click();
	await expect(todo.getByText(collabTitle, { exact: true })).toBeVisible();
	await page.reload();
	await expect(todo.getByText(collabTitle, { exact: true })).toBeVisible();
	await expect(page.getByLabel(format('tasks.assigneeFor', { title: collabTitle }))).toHaveValue(
		''
	);

	const bobId = '33333333-3333-3333-3333-333333333333';
	const reassignPromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/tasks/') && response.request().method() === 'PATCH'
	);
	await page.getByLabel(format('tasks.assigneeFor', { title: collabTitle })).selectOption(bobId);
	const reassignResponse = await reassignPromise;
	expect(reassignResponse.status()).toBe(200);

	const statusPromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/tasks/') && response.request().method() === 'PATCH'
	);
	await page
		.getByLabel(format('tasks.statusFor', { title: collabTitle }))
		.selectOption('InProgress');
	const statusResponse = await statusPromise;
	expect(statusResponse.status()).toBe(200);
	await expect(inProgress.getByText(collabTitle, { exact: true })).toBeVisible();

	const filterPromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/tasks?') &&
			response.url().includes(`assignee_id=${bobId}`) &&
			response.request().method() === 'GET'
	);
	await page.getByLabel(t['tasks.filterAssignee']).selectOption(bobId);
	const filterResponse = await filterPromise;
	expect(filterResponse.status()).toBe(200);
	await expect(inProgress.getByText(collabTitle, { exact: true })).toBeVisible();
	await expect(inProgress.getByText('Set up CI/CD pipeline', { exact: true })).toBeVisible();
	await expect(todo.getByText(title, { exact: true })).toHaveCount(0);

	await page.getByLabel(t['tasks.filterAssignee']).selectOption('');
	await expect(todo.getByText(title, { exact: true })).toBeVisible();
	await auditAccessibility(page, '/tasks (collaborative board)');
	await capture(page, '02b-tasks-collaborative-light.png');

	const taskDeletePromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/tasks/') && response.request().method() === 'DELETE'
	);
	await page
		.getByRole('button', { name: format('tasks.deleteFor', { title: collabTitle }) })
		.click();
	await page.getByRole('button', { name: t['tasks.deleteConfirm'], exact: true }).click();
	const taskDeleteResponse = await taskDeletePromise;
	expect(taskDeleteResponse.status()).toBe(204);
	await expect(page.getByText(collabTitle, { exact: true })).toHaveCount(0);

	// 5. files — verify initial GET empty state, real multipart upload, and persistence across page.reload().
	const filesListResponsePromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/files?workspace_id=') &&
			response.request().method() === 'GET'
	);
	await page.goto('/files');
	await expect(page).toHaveTitle('Arquivos · Flora');
	const filesListResponse = await filesListResponsePromise;
	expect(filesListResponse.status()).toBe(200);
	await expect(page.getByRole('heading', { name: t['files.title'], level: 1 })).toBeVisible();
	await expect(page.getByLabel(t['files.workspace'])).toBeEnabled();
	await expect(page.getByRole('alert')).toHaveCount(0);
	await expect(page.getByText(t['files.empty'])).toBeVisible();
	await auditAccessibility(page, '/files');
	await capture(page, '04-files-workspace.png');

	// 5b. upload real file and reload page to confirm DB-backed persistence in UI.
	const uploadedFileName = 'relatorio-ciclo-117.txt';
	const uploadPromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/files/upload') && response.request().method() === 'POST'
	);
	await page.getByLabel(t['file.selectInput']).setInputFiles({
		name: uploadedFileName,
		mimeType: 'text/plain',
		buffer: Buffer.from('evidencia e2e flora ciclo 117', 'utf8')
	});
	const uploadResponse = await uploadPromise;
	expect(uploadResponse.status()).toBe(201);
	await expect(page.getByText(format('files.uploaded', { name: uploadedFileName }))).toBeVisible();
	await expect(page.getByText(uploadedFileName, { exact: true })).toBeVisible();
	await capture(page, '05-files-uploaded.png');

	const reloadFilesPromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/files?workspace_id=') &&
			response.request().method() === 'GET'
	);
	await page.reload();
	const reloadFilesResponse = await reloadFilesPromise;
	expect(reloadFilesResponse.status()).toBe(200);
	await expect(page.getByText(uploadedFileName, { exact: true })).toBeVisible();
	await expect(page.getByText(t['files.empty'])).toHaveCount(0);
	await auditAccessibility(page, '/files (populated after reload)');
	await capture(page, '06-files-persisted-after-reload.png');

	// 5c. authorized download: the UI must fetch with Bearer, not a bare <a href>.
	const downloadResponsePromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/files/download/') && response.request().method() === 'GET'
	);
	const downloadPromise = page.waitForEvent('download');
	await page.getByRole('button', { name: t['file.download'] }).click();
	const downloadResponse = await downloadResponsePromise;
	expect(downloadResponse.status()).toBe(200);
	expect(downloadResponse.request().headers()['authorization']).toMatch(/^Bearer /);
	const download = await downloadPromise;
	expect(download.suggestedFilename()).toBe(uploadedFileName);
	await capture(page, '07-files-authorized-download.png');

	// 5d. owner deletes the uploaded file through the accessible inline confirmation.
	const deleteResponsePromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/files/') && response.request().method() === 'DELETE'
	);
	await page.getByRole('button', { name: `${t['file.delete']} ${uploadedFileName}` }).click();
	await page
		.getByRole('button', { name: `${t['file.deleteConfirm']} ${uploadedFileName}` })
		.click();
	const deleteResponse = await deleteResponsePromise;
	expect(deleteResponse.status()).toBe(204);
	expect(deleteResponse.request().headers()['authorization']).toMatch(/^Bearer /);
	await expect(page.getByText(uploadedFileName, { exact: true })).toHaveCount(0);
	const reloadAfterDeletePromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/files?workspace_id=') &&
			response.request().method() === 'GET'
	);
	await page.reload();
	const reloadAfterDeleteResponse = await reloadAfterDeletePromise;
	expect(reloadAfterDeleteResponse.status()).toBe(200);
	await expect(page.getByText(uploadedFileName, { exact: true })).toHaveCount(0);
	await auditAccessibility(page, '/files after delete');
	await capture(page, '08-files-deleted.png');

	// The in-memory general limiter (100/min/IP) is shared by every app boot
	// this smoke drives from one IP; drain once here so the notifications
	// steps below cannot hit a 429 (same pattern as the later waits).
	await page.waitForTimeout(61_000);

	// 6. notifications — honest navigation (no fake AI drawer) and org-scoped /notifications.
	await expect(page.getByRole('button', { name: t['nav.openAiPanel'] })).toHaveCount(0);

	const notificationsListPromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/notifications') && response.request().method() === 'GET'
	);
	await page.getByRole('link', { name: t['nav.notifications'] }).click();
	const notificationsListResponse = await notificationsListPromise;
	expect(notificationsListResponse.status()).toBe(200);
	await expect(page).toHaveURL(/\/notifications$/);
	await expect(
		page.getByRole('heading', { name: t['notifications.title'], level: 1 })
	).toBeVisible();
	await expect(page.getByRole('alert')).toHaveCount(0);
	await expect(page.getByText(t['notifications.empty'])).toBeVisible();
	await auditAccessibility(page, '/notifications');
	await capture(page, '07-notifications-empty.png');

	// 6b. notifications populated — 2 unread items, plural sidebar badge, and WCAG 2.2 AA audit.
	const targetMention = crypto.randomUUID();
	const targetAssignment = crypto.randomUUID();
	runSql(`
		INSERT INTO notifications (organization_id, user_id, event_type, target_id, target_url, is_read)
		VALUES
			('${ACME_ID}'::uuid, '${ALICE_ID}'::uuid, 'Mention', '${targetMention}'::uuid, '/channels', false),
			('${ACME_ID}'::uuid, '${ALICE_ID}'::uuid, 'Assignment', '${targetAssignment}'::uuid, '/tasks', false);
	`);

	const refreshPromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/notifications') && response.request().method() === 'GET'
	);
	await page.getByRole('button', { name: t['notifications.refresh'], exact: true }).click();
	const refreshResponse = await refreshPromise;
	expect(refreshResponse.status()).toBe(200);
	await expect(page.getByText(t['notifications.type.Mention'], { exact: true })).toBeVisible();
	await expect(page.getByText(t['notifications.type.Assignment'], { exact: true })).toBeVisible();
	await expect(
		page.getByRole('link', {
			name: `${t['nav.notifications']} 2 ${t['notifications.unreadPlural']}`,
			exact: true
		})
	).toBeVisible();
	await auditAccessibility(page, '/notifications (2 unread)');
	await capture(page, '08-notifications-2-unread.png');

	// 6c. single mark-as-read (POST /api/v1/notifications/{id}/read) + singular "1 não lida" verification.
	const markSinglePromise = page.waitForResponse(
		(response) =>
			/\/api\/v1\/notifications\/[^/]+\/read$/.test(new URL(response.url()).pathname) &&
			response.request().method() === 'POST'
	);
	await page
		.getByRole('button', { name: t['notifications.markRead'], exact: true })
		.first()
		.click();
	const markSingleResponse = await markSinglePromise;
	expect(markSingleResponse.status()).toBe(204);
	await expect(page.getByText(t['notifications.read'], { exact: true })).toHaveCount(1);
	await expect(page.getByText(t['notifications.unread'], { exact: true })).toHaveCount(1);
	await expect(
		page.getByRole('link', {
			name: `${t['nav.notifications']} 1 ${t['notifications.unreadSingular']}`,
			exact: true
		})
	).toBeVisible();
	await auditAccessibility(page, '/notifications (1 unread singular)');
	await capture(page, '09-notifications-1-unread-singular.png');

	// 6d. filter "Não lidas", bulk "Marcar todas como lidas", empty unread state, and switch to "Todas".
	await page.getByRole('button', { name: t['notifications.filterUnread'], exact: true }).click();
	await expect(page.getByText(t['notifications.unread'], { exact: true })).toHaveCount(1);
	await expect(page.getByText(t['notifications.read'], { exact: true })).toHaveCount(0);
	await capture(page, '10-notifications-filter-unread.png');

	const readAllPromise = page.waitForResponse(
		(response) =>
			response.url().includes('/api/v1/notifications/read-all') &&
			response.request().method() === 'POST'
	);
	await page.getByRole('button', { name: t['notifications.markAllRead'] }).click();
	const readAllResponse = await readAllPromise;
	expect(readAllResponse.status()).toBe(204);
	await expect(page.getByText(t['notifications.emptyUnread'])).toBeVisible();
	await expect(page.getByRole('button', { name: t['notifications.markAllRead'] })).toBeDisabled();
	await expect(page.getByRole('link', { name: t['nav.notifications'], exact: true })).toBeVisible();
	await capture(page, '11-notifications-empty-unread-filter.png');

	await page.getByRole('button', { name: t['notifications.filterAll'], exact: true }).click();
	await expect(page.getByText(t['notifications.read'], { exact: true })).toHaveCount(2);
	await expect(page.getByText(t['notifications.unread'], { exact: true })).toHaveCount(0);
	await capture(page, '12-notifications-all-read.png');

	// 6e. click "Abrir destino" safely navigates to /channels or /tasks, then return to /notifications.
	await page.getByRole('link', { name: t['notifications.openTarget'] }).first().click();
	await expect(page).toHaveURL(/\/(channels|tasks)$/);
	await page.goto('/notifications');
	await expect(page).toHaveTitle('Notificações · Flora');
	await expect(page.getByText(t['notifications.read'], { exact: true })).toHaveCount(2);

	// 6f. collapsed sidebar (isSidebarOpen === false) accessible icon-only navigation + WCAG audit.
	await page.getByRole('button', { name: t['nav.closeSidebar'], exact: true }).click();
	await settleAnimations(page);
	await expect(page.getByRole('button', { name: t['nav.openSidebar'], exact: true })).toBeVisible();
	await expect(page.getByRole('link', { name: t['nav.channels'], exact: true })).toBeVisible();
	await expect(page.getByRole('link', { name: t['nav.tasks'], exact: true })).toBeVisible();
	await expect(page.getByRole('link', { name: t['nav.files'], exact: true })).toBeVisible();
	await expect(page.getByRole('link', { name: t['nav.notifications'], exact: true })).toBeVisible();
	await expect(page.getByRole('button', { name: t['nav.myAccount'], exact: true })).toBeVisible();
	await auditAccessibility(page, '/notifications (sidebar collapsed)');
	await capture(page, '13-sidebar-collapsed.png');
	await page.getByRole('button', { name: t['nav.openSidebar'], exact: true }).click();
	await settleAnimations(page);

	// 7. dms — direct navigation to /dms shows the working 1:1 DM screen (empty state in the seed).
	// The preceding smoke steps can exhaust the general 100 req/60s bucket on CI (the
	// layout now also loads the caller's own permissions once per session); drain it
	// before the conversation steps below, like the existing 7c compensation.
	await page.waitForTimeout(61_000);
	await page.goto('/dms');
	await expect(page).toHaveTitle('Mensagens diretas · Flora');
	await expect(page.getByRole('heading', { name: t['dms.title'], level: 1 })).toBeVisible();
	await expect(page.getByText(t['dms.emptyList'])).toBeVisible();
	await expect(page.getByLabel(t['dms.selectMember'])).toBeVisible();
	await expect(page.getByRole('alert')).toHaveCount(0);
	await auditAccessibility(page, '/dms');
	await capture(page, '14-dms-empty-state.png');

	// 7b. draft reset — typing in one conversation then switching must clear the composer.
	const dmMemberSelect = page.getByLabel(t['dms.selectMember']);
	await dmMemberSelect.selectOption({ label: 'Bob Builder' });
	await page.getByRole('button', { name: t['dms.open'], exact: true }).click();
	await expect(page.getByRole('heading', { name: 'Bob Builder', level: 2 })).toBeVisible();
	const composer = page.getByLabel(t['dms.placeholder']);
	await expect(composer).toBeEnabled();
	await composer.fill('rascunho bob');
	await dmMemberSelect.selectOption({ label: 'Carol Viewer' });
	await page.getByRole('button', { name: t['dms.open'], exact: true }).click();
	await expect(page.getByRole('heading', { name: 'Carol Viewer', level: 2 })).toBeVisible();
	await expect(composer).toHaveValue('');
	await expect(page.getByRole('button', { name: t['dms.send'] })).toBeDisabled();
	await capture(page, '16-dms-draft-reset.png');
	const conversationList = page
		.locator('section')
		.filter({ has: page.getByLabel(t['dms.selectMember']) });
	await composer.fill('rascunho carol');
	await conversationList.getByRole('button', { name: /Bob Builder/ }).click();
	await expect(page.getByRole('heading', { name: 'Bob Builder', level: 2 })).toBeVisible();
	await expect(composer).toHaveValue('');
	await composer.fill('rascunho bob');
	await conversationList.getByRole('button', { name: /Bob Builder/ }).click();
	await expect(page.getByRole('heading', { name: 'Bob Builder', level: 2 })).toBeVisible();
	await expect(composer).toHaveValue('rascunho bob');
	await auditAccessibility(page, '/dms (conversation selected)');

	// 7c. dm message author actions — send, edit with "editada" badge, delete with confirmation.
	// The preceding smoke steps can exhaust the general 100 req/60s bucket on CI.
	await page.waitForTimeout(61_000);
	const dmMessage = `e2e dm ${suffix}`;
	await composer.fill(dmMessage);
	await page.getByRole('button', { name: t['dms.send'], exact: true }).click();
	const dmRow = page.locator('article[data-message-id]', { hasText: dmMessage });
	await expect(dmRow).toHaveCount(1);
	await expect(dmRow).toContainText(dmMessage);
	await dmRow.getByRole('button', { name: /Editar mensagem/ }).click();
	const editBox = page.getByRole('textbox', { name: t['chat.editPlaceholder'] });
	await editBox.fill(`${dmMessage} editada`);
	await page.getByRole('button', { name: t['chat.save'], exact: true }).click();
	const editedDmRow = page.locator('article[data-message-id]', {
		hasText: `${dmMessage} editada`
	});
	await expect(editedDmRow).toHaveCount(1);
	await expect(editedDmRow.getByText(t['chat.edited'], { exact: true })).toBeVisible();
	await auditAccessibility(page, '/dms (message actions)');
	await capture(page, '17-dm-message-actions.png');
	await editedDmRow.getByRole('button', { name: /Excluir mensagem/ }).click();
	await editedDmRow.getByRole('button', { name: t['chat.deleteConfirm'] }).click();
	await expect(page.getByText(`${dmMessage} editada`, { exact: true })).toHaveCount(0);
	await expect(page.getByText(t['dms.noMessages'])).toBeVisible();

	// 7c-2. realtime peer delivery — a second authenticated context (Bob) sends a DM through
	// the UI while Alice keeps this conversation open; Alice must append it without reloading.
	const bobContext = await browser.newContext({
		storageState: path.resolve(import.meta.dirname, '../../playwright/.auth/bob.json'),
		baseURL: process.env.E2E_FRONTEND_ORIGIN ?? 'http://127.0.0.1:4173'
	});
	let isBobClosed = false;
	try {
		const bobPage = await bobContext.newPage();
		await bobPage.goto('/select-org');
		// 188: Bob also has exactly one organization, so selection is automatic.
		await expect(bobPage).toHaveURL(/\/tasks$/);
		await bobPage.goto('/dms');
		await expect(bobPage.getByRole('heading', { name: t['dms.title'], level: 1 })).toBeVisible();
		await bobPage.getByLabel(t['dms.selectMember']).selectOption({ label: 'Alice Admin' });
		await bobPage.getByRole('button', { name: t['dms.open'], exact: true }).click();
		await expect(bobPage.getByRole('heading', { name: 'Alice Admin', level: 2 })).toBeVisible();
		const bobComposer = bobPage.getByLabel(t['dms.placeholder']);
		await expect(bobComposer).toBeEnabled();

		const realtimeMessage = `e2e rt ${suffix}`;
		const incomingMarkRead = page.waitForResponse(
			(response) =>
				/\/api\/v1\/dms\/[^/]+\/read$/.test(new URL(response.url()).pathname) &&
				response.request().method() === 'POST'
		);
		await bobComposer.fill(realtimeMessage);
		await bobPage.getByRole('button', { name: t['dms.send'], exact: true }).click();
		await expect(
			bobPage.locator('article[data-message-id]', { hasText: realtimeMessage })
		).toHaveCount(1);

		const realtimeRow = page.locator('article[data-message-id]', { hasText: realtimeMessage });
		await expect(realtimeRow).toHaveCount(1);
		await expect(realtimeRow).toContainText(realtimeMessage);
		// The selected conversation marks the incoming peer message read as it arrives.
		const markReadResponse = await incomingMarkRead;
		expect(markReadResponse.status()).toBe(204);

		await capture(page, '19-dm-realtime.png');
		// Live edit: Bob edits his message; Alice must see the edited text and badge without reloading.
		const editedRealtimeMessage = `${realtimeMessage} editada`;
		await bobPage
			.locator('article[data-message-id]', { hasText: realtimeMessage })
			.getByRole('button', { name: /Editar mensagem/ })
			.click();
		await bobPage
			.getByRole('textbox', { name: t['chat.editPlaceholder'] })
			.fill(editedRealtimeMessage);
		await bobPage.getByRole('button', { name: t['chat.save'], exact: true }).click();
		const editedRealtimeRow = bobPage.locator('article[data-message-id]', {
			hasText: editedRealtimeMessage
		});
		await expect(editedRealtimeRow).toHaveCount(1);
		await expect(editedRealtimeRow.getByText(t['chat.edited'], { exact: true })).toBeVisible();

		const aliceEditedRealtimeRow = page.locator('article[data-message-id]', {
			hasText: editedRealtimeMessage
		});
		await expect(aliceEditedRealtimeRow).toHaveCount(1);
		await expect(aliceEditedRealtimeRow.getByText(t['chat.edited'], { exact: true })).toBeVisible();

		// 184: Bob is Member without message:delete — the delete affordance
		// must be absent for his own message (server would 403; DMs have no
		// peer-moderation bypass). Alice's own-message delete above retains
		// delete coverage; here the row must simply survive.
		await expect(editedRealtimeRow.getByRole('button', { name: /Excluir mensagem/ })).toHaveCount(
			0
		);
		await expect(
			bobPage.locator('article[data-message-id]', { hasText: editedRealtimeMessage })
		).toHaveCount(1);
		await capture(page, '20-dm-realtime-edit-delete.png');

		// Presence snapshot: Alice reloads /dms while Bob's socket is live;
		// remount resets local presence state, so Online must come from the REST snapshot.
		// Wait for Alice's new WS to open and subscribe to the DM before dropping Bob's
		// socket. The hub is best-effort with no replay, so a PresenceChanged broadcast
		// before the socket exists is lost. Frames only flow after open, and the server
		// answers the client's SubscribeDm with DmSubscribed, which proves hub membership.
		const dmSubscribed = (async () => {
			const socket = await page.waitForEvent('websocket', {
				predicate: (candidate) => candidate.url().includes('/ws')
			});
			await socket.waitForEvent('framereceived', {
				predicate: (frame) => {
					const payload =
						typeof frame.payload === 'string' ? frame.payload : frame.payload.toString('utf8');
					return payload.includes('DmSubscribed');
				},
				timeout: 15_000
			});
		})();
		await page.reload();
		await dmSubscribed;
		await expect(page.getByRole('heading', { name: t['dms.title'], level: 1 })).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Bob Builder', level: 2 })).toBeVisible();
		const dmHeader = page.getByRole('heading', { name: 'Bob Builder', level: 2 }).locator('..');
		await expect(dmHeader.getByText('Online', { exact: true })).toBeVisible();

		// Closing Bob's context drops his socket; Alice flips to Offline without reloading.
		await bobContext.close();
		isBobClosed = true;
		await expect(dmHeader.getByText('Offline', { exact: true })).toBeVisible({ timeout: 15_000 });
		await capture(page, '20-dm-presence.png');
	} finally {
		if (!isBobClosed) await bobContext.close();
	}

	// 7d. unread badge — a peer message seeded by SQL survives reload, disappears on click, and stays read.
	const unreadLabel = format('dms.unreadCount', { count: 1 });
	runSql(`
		INSERT INTO dm_messages (organization_id, conversation_id, sender_id, content, created_at, updated_at)
		SELECT '${ACME_ID}'::uuid, c.id, '${bobId}'::uuid, 'e2e unread ${suffix}', clock_timestamp(), clock_timestamp()
		FROM dm_conversations c
		WHERE c.organization_id = '${ACME_ID}'::uuid
			AND c.participant_a = LEAST('${ALICE_ID}'::uuid, '${bobId}'::uuid)
			AND c.participant_b = GREATEST('${ALICE_ID}'::uuid, '${bobId}'::uuid);
		UPDATE dm_conversations
		SET updated_at = clock_timestamp()
		WHERE organization_id = '${ACME_ID}'::uuid
			AND participant_a = LEAST('${ALICE_ID}'::uuid, '${bobId}'::uuid)
			AND participant_b = GREATEST('${ALICE_ID}'::uuid, '${bobId}'::uuid);
	`);
	await page.getByRole('link', { name: t['nav.tasks'] }).click();
	await page.waitForURL(/\/tasks$/);
	// Keep the smoke under the general 100 req/60s bucket before the extra layout fetch.
	await page.waitForTimeout(61_000);
	// The sidebar total proves the badge is fetched without opening /dms and survives a reload.
	await page.reload();
	await page.waitForURL(/\/tasks$/);
	const totalUnreadLabel = format('dms.unreadCountTotal', { count: 1 });
	const sidebarTotal = page.getByLabel(totalUnreadLabel, { exact: true });
	await expect(sidebarTotal).toBeVisible();
	await expect(sidebarTotal).toHaveText('1');
	await page.getByRole('link', { name: t['nav.directMessages'] }).click();
	await expect(page).toHaveTitle('Mensagens diretas · Flora');
	await expect(page.getByRole('heading', { name: 'Bob Builder', level: 2 })).toBeVisible();
	const unreadBadge = page.getByLabel(unreadLabel);
	await expect(unreadBadge).toBeVisible();
	await expect(unreadBadge).toHaveText('1');
	await expect(sidebarTotal).toBeVisible();
	await expect(sidebarTotal).toHaveText('1');
	await auditAccessibility(page, '/dms (unread badge)');
	await capture(page, '18-dm-unread-badge.png');
	await capture(page, '18b-dm-nav-unread-total.png');

	const markReadPromise = page.waitForResponse(
		(response) =>
			/\/api\/v1\/dms\/[^/]+\/read$/.test(new URL(response.url()).pathname) &&
			response.request().method() === 'POST'
	);
	await conversationList.getByRole('button', { name: /Bob Builder/ }).click();
	const markReadResponse = await markReadPromise;
	expect(markReadResponse.status()).toBe(204);
	await expect(unreadBadge).toHaveCount(0);
	await expect(sidebarTotal).toHaveCount(0);

	// The smoke makes more than the general 100 req/60s limit on a fast CI runner.
	// Wait out one full window before the persistence reload and notification checks.
	await page.waitForTimeout(61_000);
	await page.reload();
	await expect(page).toHaveTitle('Mensagens diretas · Flora');
	await expect(page.getByRole('heading', { name: 'Bob Builder', level: 2 })).toBeVisible();
	await expect(page.getByLabel(unreadLabel)).toHaveCount(0);
	await expect(sidebarTotal).toHaveCount(0);

	// 8. dark mode (.dark) — persistent dark theme across navigations, unread cards, and WCAG 2.2 AA audits.
	await enableDarkMode(page);
	await expect
		.poll(() => page.evaluate(() => document.documentElement.classList.contains('dark')))
		.toBe(true);
	await auditAccessibility(page, '/dms (dark mode)');
	await capture(page, '15-dms-dark-mode.png');

	// Re-arm one unread notification so .dark audits both unread styling and collapsed unread aria-label.
	runSql(
		`UPDATE notifications SET is_read = false, updated_at = NOW() WHERE user_id = '${ALICE_ID}'::uuid AND target_id = '${targetMention}'::uuid;`
	);
	await page.goto('/notifications');
	await expect(page).toHaveTitle('Notificações · Flora');
	await expect
		.poll(() => page.evaluate(() => document.documentElement.classList.contains('dark')))
		.toBe(true);
	await settleAnimations(page);
	await expect(page.getByText(t['notifications.type.Mention'], { exact: true })).toBeVisible();
	await expect(page.getByText(t['notifications.unread'], { exact: true })).toBeVisible();
	await expect(
		page.getByRole('link', {
			name: `${t['nav.notifications']} 1 ${t['notifications.unreadSingular']}`,
			exact: true
		})
	).toBeVisible();
	await auditAccessibility(page, '/notifications (dark mode)');
	await capture(page, '16-notifications-dark-mode.png');

	// Verify collapsed sidebar aria-label with unread count > 0, then expand cleanly.
	await page.getByRole('button', { name: t['nav.closeSidebar'], exact: true }).click();
	await settleAnimations(page);
	await expect(
		page.getByRole('link', {
			name: `${t['nav.notifications']} (1 ${t['notifications.unreadSingular']})`,
			exact: true
		})
	).toBeVisible();
	await page.getByRole('button', { name: t['nav.openSidebar'], exact: true }).click();
	await settleAnimations(page);

	await page.goto('/tasks');
	await expect(page).toHaveTitle('Tarefas · Flora');
	await expect
		.poll(() => page.evaluate(() => document.documentElement.classList.contains('dark')))
		.toBe(true);
	await settleAnimations(page);
	await expect(page.getByRole('heading', { name: t['tasks.title'], level: 1 })).toBeVisible();
	await expect(page.getByText(title, { exact: true })).toBeVisible();
	await auditAccessibility(page, '/tasks (dark mode)');
	await capture(page, '17-tasks-dark-mode.png');

	// 9. Theme selector & RBAC roles admin UI (/settings): verify dark selector state, audit dark, create (POST 201), reload persistence, edit (PATCH 200), switch theme via UI + reload persistence, audit light, delete (DELETE 204).
	await page.goto('/settings');
	await expect(page).toHaveTitle('Configurações · Flora');
	await expect
		.poll(() => page.evaluate(() => document.documentElement.classList.contains('dark')))
		.toBe(true);
	await settleAnimations(page);
	await expect(page.getByRole('heading', { name: t['theme.title'], level: 2 })).toBeVisible();
	const lightThemeButton = page.getByRole('button', { name: t['theme.light'], exact: true });
	const darkThemeButton = page.getByRole('button', { name: t['theme.dark'], exact: true });
	await expect(darkThemeButton).toHaveAttribute('aria-pressed', 'true');
	await expect(lightThemeButton).toHaveAttribute('aria-pressed', 'false');
	await expect(page.getByText(t['theme.statusDark'], { exact: true })).toBeVisible();
	const rolesSection = page.getByRole('region', { name: t['roles.title'] });
	await expect(page.getByRole('heading', { name: t['roles.title'], level: 2 })).toBeVisible();
	await expect(rolesSection.getByText('Admin', { exact: true })).toBeVisible();
	await expect(rolesSection.getByText(t['roles.builtin'], { exact: true }).first()).toBeVisible();
	await auditAccessibility(page, '/settings (roles dark mode)');
	await capture(page, '18-settings-roles-dark.png');

	// 1a (188 pins): a failed auto-select stays on the manual page, and the
	// multi-org manual branch still works. Both restore the minted nil-org
	// token (step 1 rotated that fixed-jti session into an org-scoped one).
	const aliceState = JSON.parse(
		readFileSync(path.resolve(import.meta.dirname, '../../playwright/.auth/alice.json'), 'utf8')
	) as { origins: Array<{ localStorage: Array<{ name: string; value: string }> }> };
	const mintedAliceToken = (
		JSON.parse(
			aliceState.origins[0]?.localStorage.find((entry) => entry.name === 'flora.auth.v1')?.value ??
				'{}'
		) as { token: string }
	).token;
	expect(mintedAliceToken, 'minted alice token must exist').toBeTruthy();
	async function useMintedNilAliceSession(): Promise<void> {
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
				path.resolve(import.meta.dirname, '../../../../scripts/dev-smoke-session.sql')
			],
			{ env: { ...process.env, PGPASSWORD: process.env.PGPASSWORD ?? 'postgres' }, stdio: 'pipe' }
		);
		await page.evaluate((token: string) => {
			const raw = localStorage.getItem('flora.auth.v1');
			if (!raw) return;
			const parsed = JSON.parse(raw) as Record<string, unknown>;
			parsed.token = token;
			parsed.organizationId = null;
			parsed.workspaceId = null;
			localStorage.setItem('flora.auth.v1', JSON.stringify(parsed));
		}, mintedAliceToken);
		await page.reload();
	}
	await page.route('**/api/v1/auth/select-organization', (route) =>
		route.fulfill({
			status: 503,
			contentType: 'application/json',
			body: JSON.stringify({ error: 'service_unavailable', message: 'simulated failure' })
		})
	);
	await useMintedNilAliceSession();
	await expect(page).toHaveURL(/\/select-org$/);
	await expect(page.getByText('Acme Corporation')).toBeVisible();
	await expect(page.getByText(t['error.selectOrganization'])).toBeVisible();
	await page.unroute('**/api/v1/auth/select-organization');
	await page
		.getByText('Acme Corporation')
		.locator('xpath=../..')
		.getByRole('button', { name: t['org.select'] })
		.click();
	await expect(page).toHaveURL(/\/tasks$/);

	const orgToken = await page.evaluate(() => {
		const raw = localStorage.getItem('flora.auth.v1') ?? '{}';
		return (JSON.parse(raw) as { token: string }).token;
	});
	const manualSlug = `manual-188-${suffix}`;
	const createOrgResponse = await page.request.post(`${API_ORIGIN}/api/v1/organizations`, {
		headers: { Authorization: `Bearer ${orgToken}` },
		data: { name: 'Organização Manual 188', slug: manualSlug }
	});
	expect(createOrgResponse.status()).toBe(201);
	await useMintedNilAliceSession();
	await expect(page).toHaveURL(/\/select-org$/);
	await expect(page.getByText('Acme Corporation')).toBeVisible();
	await expect(page.getByText('Organização Manual 188')).toBeVisible();
	await page
		.getByText('Acme Corporation')
		.locator('xpath=../..')
		.getByRole('button', { name: t['org.select'] })
		.click();
	await expect(page).toHaveURL(/\/tasks$/);
	runSql(
		`DELETE FROM memberships WHERE organization_id IN (SELECT id FROM organizations WHERE slug = '${manualSlug}'); DELETE FROM roles WHERE organization_id IN (SELECT id FROM organizations WHERE slug = '${manualSlug}'); DELETE FROM workspaces WHERE organization_id IN (SELECT id FROM organizations WHERE slug = '${manualSlug}'); DELETE FROM organizations WHERE slug = '${manualSlug}';`
	);
	await page.goto('/settings');

	// The API's in-memory general rate limiter allows 100 requests/minute per IP and this smoke
	// drives the whole app from one IP. Let the sliding window drain once here so the settings and
	// members steps below cannot hit a 429 (single deterministic wait; limiter itself is unchanged).
	await page.waitForTimeout(61_000);

	// 3c (189) moved here (after the rate-limit drain): create a throwaway channel,
	// post, soft-delete it, then restore it from the deleted section.
	await page.goto('/channels');
	// The 1a pins above restore a nil-org session (workspaceId cleared), so
	// the page may land on the first workspace; pin Main Workspace explicitly.
	await page.getByLabel(t['channels.workspace'], { exact: true }).selectOption({
		label: 'Main Workspace'
	});
	await expect(page.getByRole('button', { name: '# general' })).toBeVisible();
	// 3c (189): create a throwaway channel, post, soft-delete it, then restore
	// it from the deleted section — it returns with its message readable.
	const restoreChannelName = `restaura-${suffix}`;
	await page.getByLabel(t['channels.newChannel'], { exact: true }).fill(restoreChannelName);
	const createChannelPromise = page.waitForResponse(
		(response) =>
			new URL(response.url()).pathname === '/api/v1/channels' &&
			response.request().method() === 'POST'
	);
	await page.getByRole('button', { name: t['channels.create'], exact: true }).click();
	const createChannelResponse = await createChannelPromise;
	expect(createChannelResponse.status()).toBe(201);
	const restoreChannelButton = page.getByRole('button', { name: `# ${restoreChannelName}` });
	await expect(restoreChannelButton).toBeVisible();
	await restoreChannelButton.click();
	await page.locator('textarea').fill(`e2e restore msg ${suffix}`);
	await page.getByRole('button', { name: t['chat.send'] }).click();
	await expect(page.getByText(`e2e restore msg ${suffix}`)).toBeVisible();
	await page.getByRole('button', { name: t['channels.delete'], exact: true }).click();
	const deleteChannelPromise = page.waitForResponse(
		(response) =>
			/\/api\/v1\/channels\/[^/]+$/.test(new URL(response.url()).pathname) &&
			response.request().method() === 'DELETE'
	);
	await page.getByRole('button', { name: t['channels.deleteConfirm'], exact: true }).click();
	const deleteChannelResponse = await deleteChannelPromise;
	expect(deleteChannelResponse.status()).toBe(204);
	await expect(restoreChannelButton).toHaveCount(0);
	const deletedItem = page.getByRole('listitem').filter({ hasText: restoreChannelName });
	await expect(deletedItem).toBeVisible();
	await auditAccessibility(page, '/channels (deleted section)');
	const restoreChannelPromise = page.waitForResponse(
		(response) =>
			new URL(response.url()).pathname.endsWith('/restore') &&
			response.request().method() === 'POST'
	);
	await page
		.getByRole('button', {
			name: format('channels.restoreAria', { name: restoreChannelName }),
			exact: true
		})
		.click();
	const restoreChannelResponse = await restoreChannelPromise;
	expect(restoreChannelResponse.status()).toBe(200);
	await restoreChannelButton.click();
	await expect(page.getByText(`e2e restore msg ${suffix}`)).toBeVisible();
	await capture(page, '03b-channel-restored.png');

	await page.goto('/settings');

	const roleName = `Auditor E2E ${suffix}`;
	const updatedRoleName = `Auditor E2E ${suffix} Editado`;
	await page.getByLabel(t['roles.name'], { exact: true }).fill(roleName);
	await page.getByLabel(t['roles.descriptionLabel'], { exact: true }).fill('Auditoria E2E');
	await page.getByLabel('org:read', { exact: true }).check();
	const createRolePromise = page.waitForResponse(
		(response) =>
			new URL(response.url()).pathname === '/api/v1/roles' && response.request().method() === 'POST'
	);
	await page.getByRole('button', { name: t['roles.create'], exact: true }).click();
	const createRoleResponse = await createRolePromise;
	expect(createRoleResponse.status()).toBe(201);
	await expect(rolesSection.getByText(roleName, { exact: true })).toBeVisible();

	await page.reload();
	await settleAnimations(page);
	await expect(rolesSection.getByText(roleName, { exact: true })).toBeVisible();

	await page
		.getByRole('button', { name: format('roles.edit', { name: roleName }), exact: true })
		.click();
	await page.getByLabel(t['roles.name'], { exact: true }).fill(updatedRoleName);
	await page.getByLabel('task:read', { exact: true }).check();
	const updateRolePromise = page.waitForResponse(
		(response) =>
			/\/api\/v1\/roles\/[^/]+$/.test(new URL(response.url()).pathname) &&
			response.request().method() === 'PATCH'
	);
	await page.getByRole('button', { name: t['roles.save'], exact: true }).click();
	const updateRoleResponse = await updateRolePromise;
	expect(updateRoleResponse.status()).toBe(200);
	await expect(rolesSection.getByText(updatedRoleName, { exact: true })).toBeVisible();

	await page.emulateMedia({ colorScheme: 'light' });
	await lightThemeButton.click();
	await expect(lightThemeButton).toHaveAttribute('aria-pressed', 'true');
	await expect(darkThemeButton).toHaveAttribute('aria-pressed', 'false');
	await expect(page.getByText(t['theme.statusLight'], { exact: true })).toBeVisible();
	await expect
		.poll(() =>
			page.evaluate(() => ({
				isDark: document.documentElement.classList.contains('dark'),
				stored: localStorage.getItem('flora.theme')
			}))
		)
		.toEqual({ isDark: false, stored: 'light' });

	await page.reload();
	await settleAnimations(page);
	await expect(rolesSection.getByText(updatedRoleName, { exact: true })).toBeVisible();
	await expect(lightThemeButton).toHaveAttribute('aria-pressed', 'true');
	await expect
		.poll(() =>
			page.evaluate(() => ({
				isDark: document.documentElement.classList.contains('dark'),
				stored: localStorage.getItem('flora.theme')
			}))
		)
		.toEqual({ isDark: false, stored: 'light' });
	await auditAccessibility(page, '/settings (roles light mode)');
	await capture(page, '19-settings-roles-light.png');

	await darkThemeButton.click();
	await expect(darkThemeButton).toHaveAttribute('aria-pressed', 'true');
	await expect
		.poll(() =>
			page.evaluate(() => ({
				isDark: document.documentElement.classList.contains('dark'),
				stored: localStorage.getItem('flora.theme')
			}))
		)
		.toEqual({ isDark: true, stored: 'dark' });
	await lightThemeButton.click();
	await expect(lightThemeButton).toHaveAttribute('aria-pressed', 'true');
	await expect
		.poll(() => page.evaluate(() => document.documentElement.classList.contains('dark')))
		.toBe(false);

	// 188 ACR H1 pin: with the Sistema setting, an OS theme change live-updates
	// any page (subscription registered at the root layout), without revisiting
	// the theme selector.
	await page.getByRole('button', { name: t['theme.system'], exact: true }).click();
	await expect(page.getByText(t['theme.statusSystemLight'], { exact: true })).toBeVisible();
	await page.emulateMedia({ colorScheme: 'dark' });
	await expect
		.poll(() => page.evaluate(() => document.documentElement.classList.contains('dark')))
		.toBe(true);
	await page.goto('/tasks');
	await expect
		.poll(() => page.evaluate(() => document.documentElement.classList.contains('dark')))
		.toBe(true);
	await page.emulateMedia({ colorScheme: 'light' });
	await expect
		.poll(() => page.evaluate(() => document.documentElement.classList.contains('dark')))
		.toBe(false);
	await page.goto('/settings');
	await page.getByRole('button', { name: t['theme.light'], exact: true }).click();
	await expect
		.poll(() =>
			page.evaluate(() => ({
				isDark: document.documentElement.classList.contains('dark'),
				stored: localStorage.getItem('flora.theme')
			}))
		)
		.toEqual({ isDark: false, stored: 'light' });

	const deleteRolePromise = page.waitForResponse(
		(response) =>
			/\/api\/v1\/roles\/[^/]+$/.test(new URL(response.url()).pathname) &&
			response.request().method() === 'DELETE'
	);
	await page
		.getByRole('button', { name: format('roles.delete', { name: updatedRoleName }), exact: true })
		.click();
	const deleteRoleResponse = await deleteRolePromise;
	expect(deleteRoleResponse.status()).toBe(204);
	await expect(rolesSection.getByText(updatedRoleName, { exact: true })).toHaveCount(0);

	// 10. Organization members RBAC UI (/settings): list seeded members, assign role + reload persistence + restore, revoke & re-add, WCAG & capture.
	const membersSection = page.getByRole('region', { name: t['members.title'] });
	const membersHeading = page.getByRole('heading', { name: t['members.title'], level: 2 });
	await expect(membersHeading).toBeVisible();
	await expect(membersSection.getByText('Alice Admin', { exact: true })).toBeVisible();
	await expect(membersSection.getByText(t['members.you'], { exact: true })).toBeVisible();
	await expect(
		membersSection.getByRole('button', {
			name: format('members.removeAria', { name: 'Alice Admin' }),
			exact: true
		})
	).toHaveCount(0);
	await expect(
		membersSection.getByRole('button', {
			name: format('members.saveRoleAria', { name: 'Alice Admin' }),
			exact: true
		})
	).toHaveCount(0);
	await expect(membersSection.getByText('Bob Builder', { exact: true })).toBeVisible();
	await expect(membersSection.getByText('Carol Viewer', { exact: true })).toBeVisible();

	const bobRoleSelect = page.getByLabel(format('members.roleLabel', { name: 'Bob Builder' }), {
		exact: true
	});
	await bobRoleSelect.selectOption({ label: 'Viewer' });
	const assignViewerPromise = page.waitForResponse(
		(response) =>
			/\/api\/v1\/roles\/[^/]+\/assign$/.test(new URL(response.url()).pathname) &&
			response.request().method() === 'POST'
	);
	await page
		.getByRole('button', {
			name: format('members.saveRoleAria', { name: 'Bob Builder' }),
			exact: true
		})
		.click();
	const assignViewerResponse = await assignViewerPromise;
	expect(assignViewerResponse.status()).toBe(204);

	await page.reload();
	await settleAnimations(page);
	await expect(bobRoleSelect.locator('option:checked')).toHaveText('Viewer');

	await bobRoleSelect.selectOption({ label: 'Member' });
	const restoreMemberPromise = page.waitForResponse(
		(response) =>
			/\/api\/v1\/roles\/[^/]+\/assign$/.test(new URL(response.url()).pathname) &&
			response.request().method() === 'POST'
	);
	await page
		.getByRole('button', {
			name: format('members.saveRoleAria', { name: 'Bob Builder' }),
			exact: true
		})
		.click();
	const restoreMemberResponse = await restoreMemberPromise;
	expect(restoreMemberResponse.status()).toBe(204);

	const revokeCarolPromise = page.waitForResponse(
		(response) =>
			/\/api\/v1\/roles\/[^/]+\/revoke$/.test(new URL(response.url()).pathname) &&
			response.request().method() === 'POST'
	);
	await page
		.getByRole('button', {
			name: format('members.removeAria', { name: 'Carol Viewer' }),
			exact: true
		})
		.click();
	const revokeCarolResponse = await revokeCarolPromise;
	expect(revokeCarolResponse.status()).toBe(204);
	await expect(page.getByText('carol@acme.test', { exact: true })).toHaveCount(0);

	// 10b (188): recreating Carol WITH local-account creation must fail 409 with the
	// error next to the submit button (focused alert), then the existing-account
	// reuse action re-adds her without touching her credential.
	await page.getByLabel(t['members.createLocalAccount'], { exact: true }).check();
	await page.getByLabel(t['members.displayNameLabel'], { exact: true }).fill('Carol Viewer');
	await page.getByLabel(t['members.emailLabel'], { exact: true }).fill('carol@acme.test');
	await page
		.getByLabel(t['members.roleSelectLabel'], { exact: true })
		.selectOption({ label: 'Viewer' });
	await page.locator('#member-password').fill('CarolE2e!Passw0rd188');
	const conflictCarolPromise = page.waitForResponse(
		(response) =>
			new URL(response.url()).pathname === '/api/v1/roles/members' &&
			response.request().method() === 'POST'
	);
	await page.getByRole('button', { name: t['members.addSubmit'], exact: true }).click();
	const conflictCarolResponse = await conflictCarolPromise;
	expect(conflictCarolResponse.status()).toBe(409);
	const submitError = page.locator('#member-submit-error');
	await expect(submitError).toBeVisible();
	await expect(submitError).toContainText(t['members.accountExistsConflict']);
	await expect(submitError).toBeFocused();
	await expect(page.getByLabel(t['members.emailLabel'], { exact: true })).toHaveAttribute(
		'aria-describedby',
		'member-submit-error'
	);
	// 188 ACR: audit the focused error state itself, while it is visible.
	await auditAccessibility(page, '/settings (member conflict error)');
	const addCarolPromise = page.waitForResponse(
		(response) =>
			new URL(response.url()).pathname === '/api/v1/roles/members' &&
			response.request().method() === 'POST'
	);
	await page.getByRole('button', { name: t['members.addExistingSubmit'], exact: true }).click();
	const addCarolResponse = await addCarolPromise;
	expect(addCarolResponse.status()).toBe(201);
	await expect(page.getByText('carol@acme.test', { exact: true })).toBeVisible();

	await membersHeading.scrollIntoViewIfNeeded();
	await auditAccessibility(page, '/settings (members light mode)');
	await capture(page, '20-settings-members-light.png');

	// 11. Provision a new local user with CSPRNG password generator and verify real login
	const dianaEmail = `diana.e2e.${suffix}@acme.test`;
	await page.getByLabel(t['members.createLocalAccount'], { exact: true }).check();
	await page.getByLabel(t['members.displayNameLabel'], { exact: true }).fill('Diana Prince');
	await page.getByLabel(t['members.emailLabel'], { exact: true }).fill(dianaEmail);
	await page.getByRole('button', { name: t['password.generate'], exact: true }).click();

	const memberPasswordInput = page.locator('#member-password');
	await expect(memberPasswordInput).toHaveAttribute('type', 'text');
	const generatedPassword = await memberPasswordInput.inputValue();
	expect(generatedPassword).toMatch(/^[A-Za-z2-9!@%+=]{6}(-[A-Za-z2-9!@%+=]{6}){3}$/);

	await page.getByRole('button', { name: t['password.copy'], exact: true }).click();
	await auditAccessibility(page, '/settings (create local user light mode)');
	await capture(page, '21-settings-create-user-generated-light.png');

	const provisionPromise = page.waitForResponse(
		(response) =>
			new URL(response.url()).pathname === '/api/v1/roles/members' &&
			response.request().method() === 'POST'
	);
	await page.getByRole('button', { name: t['members.addSubmit'], exact: true }).click();
	const provisionResponse = await provisionPromise;
	expect(provisionResponse.status()).toBe(201);
	await expect(page.getByText('Diana Prince', { exact: true })).toBeVisible();

	const loginCheck = await page.request.post(`${API_ORIGIN}/api/v1/auth/password/login`, {
		data: {
			email: dianaEmail,
			password: generatedPassword
		}
	});
	expect(loginCheck.status()).toBe(200);

	await enableDarkMode(page);
	await page.getByLabel(t['members.createLocalAccount'], { exact: true }).check();
	await page.getByRole('button', { name: t['password.generate'], exact: true }).click();
	await auditAccessibility(page, '/settings (create local user dark mode)');
	await capture(page, '22-settings-create-user-generated-dark.png');

	// 10. Page titles — every route must own its document.title, including
	//     client-side navigation back to the marketing page (regression A4 of PR #510).
	await page.evaluate(() => localStorage.clear());
	await page.goto('/login');
	await expect(page).toHaveTitle('Entrar · Flora');
	await page.getByRole('link', { name: 'Voltar ao início' }).click();
	await expect(page).toHaveURL(/\/$/);
	await expect(page).toHaveTitle('Flora Workspace — código aberto para a sua empresa');
	await expect(page.locator('head title')).toHaveCount(1);
});
