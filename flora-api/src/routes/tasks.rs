//! Task management API routes.

use axum::{
    Router,
    extract::{DefaultBodyLimit, Multipart, Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{Json, Response},
    routing::{delete, get, patch, post},
};
use serde::{Deserialize, Serialize};
use sqlx::{Acquire, PgConnection};
use uuid::Uuid;

use flora_core::error::{Error, Result};
use flora_core::models::{Notification, NotificationType, Pagination, Task, TaskStatus};
use flora_core::repositories::{PgTaskRepository, PgUserRepository};
use flora_core::rls::{TenantTx, begin_tenant};
use flora_core::utils::csv;
use sqlx::PgPool;
use std::collections::HashMap;
use std::str::FromStr;

use crate::AppState;
use crate::extractors::AuthExtractor;
use crate::tenant::{
    ensure_any_permission_in_tx, ensure_user_in_org_in_tx, ensure_workspace_in_org_in_tx,
};

// 186: canonical policy slices (self-assign/unassign stay at write level
// at the call sites, per 178).
use flora_core::models::role::policy::{
    TASK_ASSIGN as TASK_ASSIGN_PERMISSIONS, TASK_DELETE as TASK_DELETE_PERMISSIONS,
    TASK_WRITE as TASK_WRITE_PERMISSIONS,
};

/// Query parameters for `GET /tasks`. Omitting the workspace keeps the legacy
/// organization-wide view; supplying it scopes the list to that workspace.
#[derive(Debug, Deserialize)]
pub struct ListTasksQuery {
    /// Workspace selected in the UI; validated against the session organization.
    pub workspace_id: Option<Uuid>,
    /// Optional assignee filter; validated against the session organization.
    pub assignee_id: Option<Uuid>,
}

/// Request body for creating a task.
#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    /// The task title.
    pub title: String,
    /// Optional task description.
    pub description: Option<String>,
    /// The workspace ID.
    pub workspace_id: Uuid,
    /// Optional assignee user ID.
    pub assignee_id: Option<Uuid>,
}

/// Deserialize the tri-state `assignee_id` of a PATCH request.
///
/// Serde maps an explicit JSON `null` on a plain `Option<Option<Uuid>>` to the
/// outer `None`, making it indistinguishable from an omitted field. With
/// `#[serde(default)]`, missing fields use the default (`None`) without calling
/// this function, so here `null` can safely mean "explicitly clear".
#[expect(
    clippy::option_option,
    reason = "tri-state PATCH assignee: omit vs explicit null vs UUID value must stay distinguishable"
)]
fn deserialize_tri_state_assignee<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<Option<Uuid>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    match value {
        serde_json::Value::Null => Ok(Some(None)),
        serde_json::Value::String(s) => Uuid::parse_str(&s)
            .map(|uuid| Some(Some(uuid)))
            .map_err(serde::de::Error::custom),
        other => Err(serde::de::Error::custom(format!(
            "assignee_id must be null or a UUID string, got {other}"
        ))),
    }
}

/// Request body for updating a task.
///
/// `assignee_id` is tri-state (021, merge-patch semantics):
/// - omitted => no change
/// - `null` => explicit unassign/clear
/// - `"<uuid>"` => assign/set
#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    /// Optional new title.
    pub title: Option<String>,
    /// Optional new description.
    pub description: Option<String>,
    /// Optional new status.
    pub status: Option<String>,
    /// Optional new assignee (tri-state: omit=no change, null=clear).
    #[serde(default, deserialize_with = "deserialize_tri_state_assignee")]
    pub assignee_id: Option<Option<Uuid>>,
}

/// Task response.
#[derive(Debug, Serialize)]
pub struct TaskResponse {
    /// The task ID.
    pub id: String,
    /// The workspace ID.
    pub workspace_id: String,
    /// The creator's user ID.
    pub creator_id: String,
    /// Optional assignee's user ID.
    pub assignee_id: Option<String>,
    /// Optional assignee's display name.
    pub assignee_name: Option<String>,
    /// The task title.
    pub title: String,
    /// Optional task description.
    pub description: Option<String>,
    /// The task status.
    pub status: String,
    /// The creation timestamp.
    pub created_at: String,
}

/// One skipped import row/item and why it was skipped.
#[derive(Debug, Serialize)]
pub struct TaskImportError {
    /// 1-based position: CSV record number (the header is record 1; a quoted
    /// newline inside a field does not advance it) or JSON item index.
    pub line: usize,
    /// Human-readable reason.
    pub message: String,
}

/// Result of a task import (CSV or JSON).
#[derive(Debug, Serialize)]
pub struct TaskImportSummary {
    /// Rows created.
    pub imported: usize,
    /// Rows rejected.
    pub skipped: usize,
    /// Per-row rejection reasons.
    pub errors: Vec<TaskImportError>,
}

/// Creates the tasks router.
pub fn create_tasks_router() -> Router<AppState> {
    Router::new()
        .route("/export", get(export_tasks))
        .route(
            "/import/json",
            // Same in-memory cap as the CSV import (spec 198).
            post(import_tasks_json).layer(DefaultBodyLimit::max(MAX_IMPORT_BYTES)),
        )
        .route(
            "/import",
            // The CSV is parsed in memory; cap the request far above the axum
            // 2 MiB default but below an unbounded upload.
            post(import_tasks).layer(DefaultBodyLimit::max(MAX_IMPORT_BYTES)),
        )
        .route("/", get(list_tasks))
        .route("/", post(create_task))
        .route("/{id}", get(get_task))
        .route("/{id}", patch(update_task))
        .route("/{id}", delete(delete_task))
}

impl From<Task> for TaskResponse {
    fn from(task: Task) -> Self {
        Self {
            id: task.id.to_string(),
            workspace_id: task.workspace_id.to_string(),
            creator_id: task.creator_id.to_string(),
            assignee_id: task.assignee_id.map(|id| id.to_string()),
            assignee_name: None,
            title: task.title,
            description: task.description,
            status: task.status.to_string(),
            created_at: task.created_at.to_rfc3339(),
        }
    }
}

async fn require_member_in_tx(
    executor: &mut PgConnection,
    user_id: Uuid,
    org_id: Uuid,
) -> Result<()> {
    let _ = PgTaskRepository::find_membership_in_tx(executor, user_id, org_id)
        .await?
        .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;
    Ok(())
}

async fn enrich_tasks_in_tx(
    pool: &PgPool,
    executor: &mut PgConnection,
    org_id: Uuid,
    tasks: Vec<Task>,
) -> Result<Vec<TaskResponse>> {
    let assignee_ids: Vec<Uuid> = tasks.iter().filter_map(|t| t.assignee_id).collect();
    let names_by_id: HashMap<Uuid, String> = PgUserRepository::new(pool.clone())
        .find_member_names_in_tx(executor, org_id, &assignee_ids)
        .await?;
    Ok(tasks
        .into_iter()
        .map(|task| {
            let assignee_name = task
                .assignee_id
                .and_then(|id| names_by_id.get(&id).cloned());
            let mut resp = TaskResponse::from(task);
            resp.assignee_name = assignee_name;
            resp
        })
        .collect())
}

async fn enrich_task_in_tx(
    pool: &PgPool,
    executor: &mut PgConnection,
    org_id: Uuid,
    task: Task,
) -> Result<TaskResponse> {
    let assignee_name = match task.assignee_id {
        Some(id) => PgUserRepository::new(pool.clone())
            .find_member_names_in_tx(executor, org_id, &[id])
            .await?
            .get(&id)
            .cloned(),
        None => None,
    };
    let mut resp = TaskResponse::from(task);
    resp.assignee_name = assignee_name;
    Ok(resp)
}

/// Reasserts the tenant GUC and commits, or rolls back on any handler error.
///
/// The handler's original error is preserved; a rollback failure is secondary.
async fn finish_tenant_tx<T>(mut tenant: TenantTx<'_>, outcome: Result<T>) -> Result<T> {
    match outcome {
        Ok(value) => {
            if let Err(err) = tenant.reassert().await {
                let _ = tenant.rollback().await;
                return Err(err);
            }
            tenant.commit().await?;
            Ok(value)
        }
        Err(err) => {
            let _ = tenant.rollback().await;
            Err(err)
        }
    }
}

/// `GET /api/v1/tasks` — List tasks.
async fn list_tasks(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Query(query): Query<ListTasksQuery>,
) -> Result<Json<Vec<TaskResponse>>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        require_member_in_tx(tenant.executor(), user_id, org_id).await?;
        if let Some(assignee_id) = query.assignee_id {
            ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, assignee_id).await?;
        }

        let pagination = Pagination {
            limit: 50,
            offset: 0,
        };
        let page = if let Some(workspace_id) = query.workspace_id {
            ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, workspace_id).await?;
            state
                .task_service
                .list_tasks_in_tx(
                    tenant.executor(),
                    workspace_id,
                    &pagination,
                    None,
                    query.assignee_id,
                )
                .await?
        } else {
            PgTaskRepository::find_by_assignee_id_in_tx(
                tenant.executor(),
                org_id,
                query.assignee_id.unwrap_or(user_id),
                &pagination,
            )
            .await?
        };

        let active_tasks: Vec<Task> = page
            .items
            .into_iter()
            .filter(|t| !t.is_deleted && t.organization_id == org_id)
            .collect();
        let tasks =
            enrich_tasks_in_tx(&state.db_pool, tenant.executor(), org_id, active_tasks).await?;

        Ok(Json(tasks))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `POST /api/v1/tasks` — Create a task.
async fn create_task(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskResponse>)> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        let _ = PgTaskRepository::find_membership_in_tx(tenant.executor(), user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;

        // C045 / OWASP A01:2021 (CWE-639/BOLA): workspace_id from the request body is a
        // selector, not proof of authorization. Reject a workspace outside the session's
        // verified organization before creating the task (defense in depth alongside RLS).
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, req.workspace_id).await?;
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            TASK_WRITE_PERMISSIONS,
        )
        .await?;
        // Assignee (when provided) must belong to the session's verified org (BOLA guard).
        if let Some(assignee_id) = req.assignee_id {
            ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, assignee_id).await?;
            // 178: assigning to another user requires task:assign (or admin).
            if assignee_id != user_id {
                ensure_any_permission_in_tx(
                    &state,
                    tenant.executor(),
                    org_id,
                    user_id,
                    TASK_ASSIGN_PERMISSIONS,
                )
                .await?;
            }
        }

        let mut task = Task::new(req.workspace_id, org_id, user_id, &req.title);
        task.description = req.description;
        task.assignee_id = req.assignee_id;

        let created = PgTaskRepository::create_in_tx(tenant.executor(), &task).await?;

        // 020/021: best-effort assignment notification on effective initial assignment.
        if let Some(assignee_id) = created.assignee_id
            && let Err(e) = maybe_notify_task_assignment_in_tx(
                tenant.executor(),
                org_id,
                None,
                Some(assignee_id),
                user_id,
                created.id,
            )
            .await
        {
            tracing::warn!(
                error = %e,
                task_id = %created.id,
                assignee_id = %assignee_id,
                "Failed to create task assignment notification"
            );
        }

        tracing::info!(task_id = %created.id, user_id = %user_id, "Task created");
        let resp = enrich_task_in_tx(&state.db_pool, tenant.executor(), org_id, created).await?;
        Ok((StatusCode::CREATED, Json(resp)))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `GET /api/v1/tasks/{id}` — Get a task.
async fn get_task(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(task_id): Path<Uuid>,
) -> Result<Json<TaskResponse>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        require_member_in_tx(tenant.executor(), user_id, org_id).await?;
        let task = state
            .task_service
            .get_task_in_tx(tenant.executor(), task_id)
            .await?;

        if task.organization_id != org_id {
            return Err(Error::Forbidden(
                "cross-organization access forbidden".to_string(),
            ));
        }

        let resp = enrich_task_in_tx(&state.db_pool, tenant.executor(), org_id, task).await?;
        Ok(Json(resp))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `PATCH /api/v1/tasks/{id}` — Update a task.
async fn update_task(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(task_id): Path<Uuid>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<Json<TaskResponse>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        require_member_in_tx(tenant.executor(), user_id, org_id).await?;
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            TASK_WRITE_PERMISSIONS,
        )
        .await?;
        let existing = state
            .task_service
            .get_task_in_tx(tenant.executor(), task_id)
            .await?;

        if existing.organization_id != org_id {
            return Err(Error::Forbidden(
                "cross-organization access forbidden".to_string(),
            ));
        }

        // 021 tri-state: omit => keep, null => clear, value => set (validate only a set).
        if let Some(Some(assignee_id)) = req.assignee_id {
            ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, assignee_id).await?;
        }
        let old_assignee_id = existing.assignee_id;
        let new_assignee_id = req.assignee_id.unwrap_or(old_assignee_id);

        // 178: reassigning to another user requires task:assign (or admin);
        // unassigning (null) and self-assignment stay at write level.
        if new_assignee_id != old_assignee_id
            && let Some(assignee_id) = new_assignee_id
            && assignee_id != user_id
        {
            ensure_any_permission_in_tx(
                &state,
                tenant.executor(),
                org_id,
                user_id,
                TASK_ASSIGN_PERMISSIONS,
            )
            .await?;
        }

        let status = req
            .status
            .as_ref()
            .and_then(|s| TaskStatus::from_str(s).ok())
            .unwrap_or(existing.status);

        let updated = Task {
            title: req.title.unwrap_or(existing.title),
            description: req.description.or(existing.description),
            assignee_id: new_assignee_id,
            status,
            updated_at: chrono::Utc::now(),
            ..existing
        };
        let result = PgTaskRepository::update_in_tx(tenant.executor(), task_id, &updated).await?;

        // 021: notify only on effective transition to an assigned, non-actor user.
        if let Err(e) = maybe_notify_task_assignment_in_tx(
            tenant.executor(),
            org_id,
            old_assignee_id,
            new_assignee_id,
            auth.user_id,
            result.id,
        )
        .await
        {
            tracing::warn!(
                error = %e,
                task_id = %result.id,
                assignee_id = ?new_assignee_id,
                "Failed to create task assignment notification"
            );
        }

        let resp = enrich_task_in_tx(&state.db_pool, tenant.executor(), org_id, result).await?;
        Ok(Json(resp))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

async fn maybe_notify_task_assignment_in_tx(
    executor: &mut PgConnection,
    org_id: Uuid,
    old_assignee_id: Option<Uuid>,
    new_assignee_id: Option<Uuid>,
    actor_id: Uuid,
    task_id: Uuid,
) -> Result<()> {
    let Some(assignee_id) = new_assignee_id else {
        return Ok(());
    };
    if Some(assignee_id) == old_assignee_id || assignee_id == actor_id {
        return Ok(());
    }

    let notification = Notification::new(
        org_id,
        assignee_id,
        NotificationType::Assignment,
        task_id,
        None,
    );
    // 022: DB-enforced unread dedup (conflict-safe/idempotent); suppression is not an error.
    // A savepoint keeps this best-effort write from aborting the tenant transaction.
    let mut savepoint = executor.begin().await.map_err(Error::from_sqlx)?;
    match PgTaskRepository::create_notification_in_tx(&mut savepoint, &notification).await {
        Ok(_) => {
            savepoint.commit().await.map_err(Error::from_sqlx)?;
            Ok(())
        }
        Err(err) => {
            let _ = savepoint.rollback().await;
            Err(err)
        }
    }
}

/// `DELETE /api/v1/tasks/{id}` — Soft-delete a task.
async fn delete_task(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Path(task_id): Path<Uuid>,
) -> Result<StatusCode> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let user_id = auth.user_id;

    let outcome = async {
        require_member_in_tx(tenant.executor(), user_id, org_id).await?;
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            TASK_DELETE_PERMISSIONS,
        )
        .await?;
        let existing = state
            .task_service
            .get_task_in_tx(tenant.executor(), task_id)
            .await?;

        if existing.organization_id != org_id {
            return Err(Error::Forbidden(
                "cross-organization access forbidden".to_string(),
            ));
        }

        state
            .task_service
            .delete_task_in_tx(tenant.executor(), task_id)
            .await?;
        tracing::info!(task_id = %task_id, "Task soft-deleted");
        Ok(StatusCode::NO_CONTENT)
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// Maximum accepted size of a task CSV import.
const MAX_IMPORT_BYTES: usize = 10 * 1024 * 1024;

/// `GET /api/v1/tasks/export?workspace_id=` — Exports a workspace's active tasks as CSV.
async fn export_tasks(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Query(query): Query<ListTasksQuery>,
) -> Result<Response> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let workspace_id = query.workspace_id.ok_or_else(|| Error::Validation {
        field: "workspace_id".to_string(),
        message: "workspace_id is required for export".to_string(),
    })?;
    let user_id = auth.user_id;
    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;

    let outcome = async {
        require_member_in_tx(tenant.executor(), user_id, org_id).await?;
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, workspace_id).await?;
        let tasks =
            PgTaskRepository::list_all_for_export_in_tx(tenant.executor(), org_id, workspace_id)
                .await?;

        let header = csv::write_row(&[
            "id",
            "title",
            "description",
            "status",
            "assignee_id",
            "created_at",
            "updated_at",
        ]);
        // UTF-8 BOM so Excel on Windows keeps pt-BR accents readable.
        let mut body = format!("\u{feff}{header}\n");
        for task in tasks {
            let assignee = task
                .assignee_id
                .map_or_else(String::new, |id| id.to_string());
            let safe_title = csv::neutralize_formula(&task.title);
            let safe_description =
                csv::neutralize_formula(task.description.as_deref().unwrap_or(""));
            let row = csv::write_row(&[
                &task.id.to_string(),
                &safe_title,
                &safe_description,
                &task.status.to_string(),
                &assignee,
                &task.created_at.to_rfc3339(),
                &task.updated_at.to_rfc3339(),
            ]);
            body.push_str(&row);
            body.push('\n');
        }
        Ok(body)
    }
    .await;

    let body = finish_tenant_tx(tenant, outcome).await?;
    let mut response = Response::new(axum::body::Body::from(body));
    let headers = response.headers_mut();
    let _ = headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    let _ = headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"flora-tasks.csv\""),
    );
    Ok(response)
}

/// One validated import row/item, ready to create (shared by CSV and JSON).
struct ValidatedImportRow {
    title: String,
    description: Option<String>,
    status: TaskStatus,
    assignee_id: Option<Uuid>,
}

/// Validates one import row/item. `title` and `description` arrive already
/// trimmed (and formula-restored for CSV); `status_raw` is the trimmed raw
/// status or `None`. Error strings match the original CSV import messages.
fn validate_import_row(
    title: &str,
    description: Option<String>,
    status_raw: Option<&str>,
    assignee_id: Option<Uuid>,
) -> std::result::Result<ValidatedImportRow, String> {
    if title.is_empty() {
        return Err("title is required".to_string());
    }
    if title.chars().count() > 255 {
        return Err("title exceeds 255 characters".to_string());
    }
    if description
        .as_deref()
        .is_some_and(|value| value.chars().count() > 5000)
    {
        return Err("description exceeds 5000 characters".to_string());
    }
    let status = match status_raw {
        Some(raw) => TaskStatus::from_str(raw)?,
        None => TaskStatus::Todo,
    };
    Ok(ValidatedImportRow {
        title: title.to_string(),
        description,
        status,
        assignee_id,
    })
}

/// One item of a JSON task import request (spec 198).
#[derive(Debug, Deserialize)]
pub struct ImportTaskItem {
    /// The task title.
    pub title: String,
    /// Optional task description.
    pub description: Option<String>,
    /// Optional status (`PascalCase` name, as in CSV; default `Todo`).
    pub status: Option<String>,
    /// Optional assignee user ID (org member; import guards apply, spec 204).
    pub assignee_id: Option<Uuid>,
}

/// JSON task import request body (spec 198).
#[derive(Debug, Deserialize)]
pub struct ImportTasksJsonRequest {
    /// Target workspace (validated against the session organization).
    pub workspace_id: Uuid,
    /// Items to import with the same per-item semantics as the CSV import.
    pub tasks: Vec<ImportTaskItem>,
}

/// `POST /api/v1/tasks/import` — Creates tasks from a multipart CSV file.
///
/// Required form fields: `workspace_id` and `file`. The CSV header must contain
/// `title`; `description` and `status` are optional. An optional `assignee_id`
/// form field defaults the assignee of rows without one (spec 206, mirroring
/// the JSON import picker). Invalid rows are reported per line and do not
/// abort the valid ones.
#[expect(
    clippy::too_many_lines,
    reason = "multipart parsing, per-row validation and the tenant write share one error path"
)]
async fn import_tasks(
    State(state): State<AppState>,
    auth: AuthExtractor,
    mut multipart: Multipart,
) -> Result<Json<TaskImportSummary>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let user_id = auth.user_id;

    let mut workspace_id = None;
    let mut form_assignee_id = None;
    let mut file_bytes = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| Error::Validation {
            field: "multipart".to_string(),
            message: format!("invalid multipart payload: {e}"),
        })?
    {
        match field.name() {
            Some("workspace_id") => {
                let text = field.text().await.map_err(|e| Error::Validation {
                    field: "workspace_id".to_string(),
                    message: format!("invalid workspace_id: {e}"),
                })?;
                workspace_id =
                    Some(Uuid::parse_str(text.trim()).map_err(|_| Error::Validation {
                        field: "workspace_id".to_string(),
                        message: "workspace_id must be a valid UUID".to_string(),
                    })?);
            }
            Some("assignee_id") => {
                let text = field.text().await.map_err(|e| Error::Validation {
                    field: "assignee_id".to_string(),
                    message: format!("invalid assignee_id: {e}"),
                })?;
                form_assignee_id =
                    Some(Uuid::parse_str(text.trim()).map_err(|_| Error::Validation {
                        field: "assignee_id".to_string(),
                        message: "assignee_id must be a valid UUID".to_string(),
                    })?);
            }
            Some("file") => {
                if file_bytes.is_some() {
                    return Err(Error::Validation {
                        field: "file".to_string(),
                        message: "only one CSV file is supported per request".to_string(),
                    });
                }
                file_bytes = Some(field.bytes().await.map_err(|e| Error::Validation {
                    field: "file".to_string(),
                    message: format!("invalid file payload: {e}"),
                })?);
            }
            _ => {}
        }
    }

    let workspace_id = workspace_id.ok_or_else(|| Error::Validation {
        field: "workspace_id".to_string(),
        message: "workspace_id form field is required".to_string(),
    })?;
    let file_bytes = file_bytes.ok_or_else(|| Error::Validation {
        field: "file".to_string(),
        message: "file form field is required".to_string(),
    })?;
    let csv_text = String::from_utf8(file_bytes.to_vec()).map_err(|_| Error::Validation {
        field: "file".to_string(),
        message: "CSV must be UTF-8".to_string(),
    })?;

    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        require_member_in_tx(tenant.executor(), user_id, org_id).await?;
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, workspace_id).await?;
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            TASK_WRITE_PERMISSIONS,
        )
        .await?;

        let records = csv::parse(&csv_text)?;
        let header = records.first().ok_or_else(|| Error::Validation {
            field: "file".to_string(),
            message: "CSV is empty".to_string(),
        })?;
        let column = |name: &str| {
            header
                .iter()
                .position(|value| value.trim().eq_ignore_ascii_case(name))
        };
        let title_index = column("title").ok_or_else(|| Error::Validation {
            field: "file".to_string(),
            message: "CSV header must contain a title column".to_string(),
        })?;
        let description_index = column("description");
        let status_index = column("status");
        let assignee_index = column("assignee_id");

        let mut summary = TaskImportSummary {
            imported: 0,
            skipped: 0,
            errors: Vec::new(),
        };
        let mut checked_assignees: std::collections::HashSet<Uuid> =
            std::collections::HashSet::new();
        for (offset, row) in records.iter().enumerate().skip(1) {
            let line = offset + 1;
            if row.iter().all(|value| value.trim().is_empty()) {
                continue;
            }
            let title = csv::restore_formula(row.get(title_index).map_or("", String::as_str));
            let description = description_index
                .and_then(|index| row.get(index))
                .map(|value| csv::restore_formula(value))
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty());
            let status_raw = status_index
                .and_then(|index| row.get(index))
                .map(|value| value.trim())
                .filter(|value| !value.is_empty());
            let assignee_raw = assignee_index
                .and_then(|index| row.get(index))
                .map(|value| value.trim())
                .filter(|value| !value.is_empty());
            let mut assignee_id = None;
            if let Some(raw) = assignee_raw {
                if let Ok(parsed) = Uuid::parse_str(raw) {
                    assignee_id = Some(parsed);
                } else {
                    summary.skipped += 1;
                    summary.errors.push(TaskImportError {
                        line,
                        message: format!("invalid assignee_id: {raw}"),
                    });
                    continue;
                }
            }
            // Rows without a column assignee fall back to the form field
            // (spec 206); an explicit cell value always wins.
            let assignee_id = assignee_id.or(form_assignee_id);
            let validated =
                match validate_import_row(title.trim(), description, status_raw, assignee_id) {
                    Ok(validated) => validated,
                    Err(message) => {
                        summary.skipped += 1;
                        summary.errors.push(TaskImportError { line, message });
                        continue;
                    }
                };

            // Assignee guards mirror create_task (spec 204): org membership
            // always; task:assign permission when assigning to someone else.
            // A guard failure is an authorization error, aborting the import.
            if let Some(assignee_id) = validated.assignee_id
                && checked_assignees.insert(assignee_id)
            {
                ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, assignee_id).await?;
                if assignee_id != user_id {
                    ensure_any_permission_in_tx(
                        &state,
                        tenant.executor(),
                        org_id,
                        user_id,
                        TASK_ASSIGN_PERMISSIONS,
                    )
                    .await?;
                }
            }

            let mut task = Task::new(workspace_id, org_id, user_id, &validated.title);
            task.description = validated.description;
            task.status = validated.status;
            task.assignee_id = validated.assignee_id;
            let _ = PgTaskRepository::create_in_tx(tenant.executor(), &task).await?;
            if let Some(assignee_id) = task.assignee_id
                && let Err(e) = maybe_notify_task_assignment_in_tx(
                    tenant.executor(),
                    org_id,
                    None,
                    Some(assignee_id),
                    user_id,
                    task.id,
                )
                .await
            {
                tracing::warn!(
                    error = %e,
                    task_id = %task.id,
                    assignee_id = %assignee_id,
                    "Failed to create task assignment notification"
                );
            }
            summary.imported += 1;
        }
        Ok(Json(summary))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}

/// `POST /api/v1/tasks/import/json` — Creates tasks from a JSON body (spec 198).
///
/// Same guards and per-item semantics as the CSV import: invalid items are
/// skipped and reported in the summary; valid ones are created in the same
/// tenant transaction. Unlike CSV, titles are NOT formula-restored (the
/// `'=...` escape is a spreadsheet concern, not a JSON one).
async fn import_tasks_json(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<ImportTasksJsonRequest>,
) -> Result<Json<TaskImportSummary>> {
    let org_id = auth.require_org().map_err(|(_s, m)| Error::Validation {
        field: "organization_id".to_string(),
        message: m,
    })?;
    let user_id = auth.user_id;
    let workspace_id = req.workspace_id;

    let mut tenant = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        require_member_in_tx(tenant.executor(), user_id, org_id).await?;
        ensure_workspace_in_org_in_tx(&state, tenant.executor(), org_id, workspace_id).await?;
        ensure_any_permission_in_tx(
            &state,
            tenant.executor(),
            org_id,
            user_id,
            TASK_WRITE_PERMISSIONS,
        )
        .await?;

        let mut summary = TaskImportSummary {
            imported: 0,
            skipped: 0,
            errors: Vec::new(),
        };
        let mut checked_assignees: std::collections::HashSet<Uuid> =
            std::collections::HashSet::new();
        for (offset, item) in req.tasks.iter().enumerate() {
            let line = offset + 1;
            let description = item
                .description
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToString::to_string);
            let status_raw = item
                .status
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty());
            let validated = match validate_import_row(
                item.title.trim(),
                description,
                status_raw,
                item.assignee_id,
            ) {
                Ok(validated) => validated,
                Err(message) => {
                    summary.skipped += 1;
                    summary.errors.push(TaskImportError { line, message });
                    continue;
                }
            };

            // Assignee guards mirror create_task (spec 204): org membership
            // always; task:assign permission when assigning to someone else.
            // A guard failure is an authorization error, aborting the import.
            if let Some(assignee_id) = validated.assignee_id
                && checked_assignees.insert(assignee_id)
            {
                ensure_user_in_org_in_tx(&state, tenant.executor(), org_id, assignee_id).await?;
                if assignee_id != user_id {
                    ensure_any_permission_in_tx(
                        &state,
                        tenant.executor(),
                        org_id,
                        user_id,
                        TASK_ASSIGN_PERMISSIONS,
                    )
                    .await?;
                }
            }

            let mut task = Task::new(workspace_id, org_id, user_id, &validated.title);
            task.description = validated.description;
            task.status = validated.status;
            task.assignee_id = validated.assignee_id;
            let _ = PgTaskRepository::create_in_tx(tenant.executor(), &task).await?;
            if let Some(assignee_id) = task.assignee_id
                && let Err(e) = maybe_notify_task_assignment_in_tx(
                    tenant.executor(),
                    org_id,
                    None,
                    Some(assignee_id),
                    user_id,
                    task.id,
                )
                .await
            {
                tracing::warn!(
                    error = %e,
                    task_id = %task.id,
                    assignee_id = %assignee_id,
                    "Failed to create task assignment notification"
                );
            }
            summary.imported += 1;
        }
        Ok(Json(summary))
    }
    .await;

    finish_tenant_tx(tenant, outcome).await
}
