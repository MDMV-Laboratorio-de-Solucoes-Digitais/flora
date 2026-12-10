//! Contract tests for notification endpoints (019: reply-in-thread wiring).

#[cfg(test)]
mod db_notifications {
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode},
    };
    use chrono::{Duration, Utc};
    use flora_api::tenant::ensure_user_in_org_in_tx;
    use flora_api::{
        routes::{
            channels::create_channels_router, notifications::create_notifications_router,
            tasks::create_tasks_router,
        },
        state::{AppState, oidc_transactions::OidcTransactionStore},
    };
    use flora_core::{
        config::Config,
        models::{
            Membership, Notification, NotificationType, Organization, Pagination, Role, Session,
            User, Workspace,
        },
        repositories::{
            PgFileRepository, PgMembershipRepository, PgMessageRepository,
            PgNotificationRepository, PgOrganizationRepository, PgRoleRepository,
            PgSessionRepository, PgTaskRepository, PgUserRepository, PgWorkspaceRepository,
        },
        rls::begin_tenant,
        services::{
            ChannelService, FileService, MessageService, NotificationService, OrganizationService,
            RbacService, SessionService, TaskService, WorkspaceService,
        },
        traits::{
            ChannelRepository, FileRepository, MembershipRepository, MessageRepository,
            NotificationRepository, OrganizationRepository, RoleRepository, SessionRepository,
            TaskRepository, UserRepository, WorkspaceRepository,
        },
        utils::jwt::{self, FloraClaims},
    };
    use serde_json::{Value, json};
    use sqlx::PgPool;
    use std::sync::Arc;
    use tower::ServiceExt;
    use uuid::Uuid;

    fn make_test_state(pool: PgPool, config: &Config) -> AppState {
        let org_repo: Arc<dyn OrganizationRepository + Send + Sync> =
            Arc::new(PgOrganizationRepository::new(pool.clone()));
        let membership_repo: Arc<dyn MembershipRepository + Send + Sync> =
            Arc::new(PgMembershipRepository::new(pool.clone()));
        let role_repo: Arc<dyn RoleRepository + Send + Sync> =
            Arc::new(PgRoleRepository::new(pool.clone()));
        let session_repo: Arc<dyn SessionRepository + Send + Sync> =
            Arc::new(PgSessionRepository::new(pool.clone()));
        let workspace_repo: Arc<dyn WorkspaceRepository + Send + Sync> =
            Arc::new(PgWorkspaceRepository::new(pool.clone()));
        let channel_repo: Arc<dyn ChannelRepository + Send + Sync> = Arc::new(
            flora_core::repositories::PgChannelRepository::new(pool.clone()),
        );
        let message_repo: Arc<dyn MessageRepository + Send + Sync> =
            Arc::new(PgMessageRepository::new(pool.clone()));
        let task_repo: Arc<dyn TaskRepository + Send + Sync> =
            Arc::new(PgTaskRepository::new(pool.clone()));
        let file_repo: Arc<dyn FileRepository + Send + Sync> =
            Arc::new(PgFileRepository::new(pool.clone()));
        let notification_repo: Arc<dyn NotificationRepository + Send + Sync> =
            Arc::new(PgNotificationRepository::new(pool.clone()));

        AppState {
            db_pool: Arc::new(pool),
            config: Arc::new(config.clone()),
            rbac_service: Arc::new(RbacService::new(
                Arc::clone(&role_repo),
                Arc::clone(&membership_repo),
            )),
            session_service: Arc::new(SessionService::new(Arc::clone(&session_repo))),
            organization_service: Arc::new(OrganizationService::new(
                Arc::clone(&org_repo),
                Arc::clone(&membership_repo),
                Arc::clone(&role_repo),
            )),
            workspace_service: Arc::new(WorkspaceService::new(Arc::clone(&workspace_repo))),
            channel_service: Arc::new(ChannelService::new(Arc::clone(&channel_repo))),
            message_service: Arc::new(MessageService::new(Arc::clone(&message_repo))),
            task_service: Arc::new(TaskService::new(Arc::clone(&task_repo))),
            file_service: Arc::new(FileService::new(
                Arc::clone(&file_repo),
                Arc::new(config.storage.clone()),
            )),
            notification_service: Arc::new(NotificationService::new(Arc::clone(
                &notification_repo,
            ))),
            search_service: None,
            messaging_service: None,
            valkey: None,
            oidc_transactions: OidcTransactionStore::new(None),
            realtime_hub: flora_api::realtime::create_hub(),
            presence: Arc::new(flora_api::realtime::PresenceTracker::default()),
        }
    }

    struct SeedUser {
        user: User,
        token: String,
    }

    struct Seed {
        org: Organization,
        workspace: Workspace,
        a: SeedUser,
        b: SeedUser,
    }

    async fn db_state() -> anyhow::Result<Option<(AppState, Config)>> {
        let Some(url) = std::env::var("FLORA_DATABASE__POSTGRES_URL")
            .ok()
            .or_else(|| std::env::var("DATABASE_URL").ok())
        else {
            anyhow::bail!(
                "FLORA_DATABASE__POSTGRES_URL/DATABASE_URL required for DB contract tests"
            );
        };

        let pool = PgPool::connect(&url).await?;
        flora_core::migrations::run_migrations(&pool).await?;
        let config = Config::default();
        let state = make_test_state(pool, &config);
        Ok(Some((state, config)))
    }

    async fn seed_two_members(state: &AppState, config: &Config) -> anyhow::Result<Seed> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());

        let org = org_repo
            .create(Organization::new(
                &format!("NotifOrg {uniq}"),
                &format!("notiforg-{uniq}"),
            ))
            .await?;
        let mut member_role = Role::new(org.id, "Member");
        member_role.permissions = json!([
            "task:write",
            "task:assign",
            "workspace:write",
            "task:read",
            "message:write"
        ]);
        let role = role_repo.create(member_role).await?;
        let workspace = workspace_repo
            .create(Workspace::new(org.id, &format!("WS {uniq}"), None))
            .await?;

        let mut users = Vec::new();
        for label in ["a", "b"] {
            let user = user_repo
                .create(User::new(
                    &format!("notif-{label}-{uniq}@example.test"),
                    "Notif Test User",
                ))
                .await?;
            let _ = membership_repo
                .create(Membership::new(user.id, org.id, role.id))
                .await?;
            let jti = format!("jti-{}-{label}", Uuid::now_v7());
            let now = Utc::now();
            let _ = session_repo
                .create(Session {
                    id: Uuid::now_v7(),
                    user_id: user.id,
                    organization_id: org.id,
                    jti: jti.clone(),
                    refresh_token_id: None,
                    id_token_hint: None,
                    client_ip: None,
                    user_agent: None,
                    expires_at: now + Duration::seconds(3600),
                    last_activity_at: now,
                    is_active: true,
                    created_at: now,
                    updated_at: now,
                })
                .await?;
            let token = jwt::encode_token(
                &FloraClaims::new(
                    user.id,
                    jti,
                    org.id,
                    &user.email,
                    config.app.session_ttl_secs,
                ),
                &config.app.jwt_secret,
            );
            users.push(SeedUser { user, token });
        }

        let b = users.pop().ok_or_else(|| anyhow::anyhow!("seed b"))?;
        let a = users.pop().ok_or_else(|| anyhow::anyhow!("seed a"))?;
        Ok(Seed {
            org,
            workspace,
            a,
            b,
        })
    }

    async fn insert_channel(
        state: &AppState,
        workspace_id: Uuid,
        organization_id: Uuid,
        name: &str,
    ) -> anyhow::Result<Uuid> {
        let id = Uuid::now_v7();
        let _ = sqlx::query(
            "INSERT INTO channels (id, workspace_id, organization_id, name, type)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(id)
        .bind(workspace_id)
        .bind(organization_id)
        .bind(name)
        .bind("Public")
        .execute(state.db_pool.as_ref())
        .await?;
        Ok(id)
    }

    fn app(state: AppState) -> Router {
        Router::new()
            .nest("/channels", create_channels_router())
            .nest("/notifications", create_notifications_router())
            .with_state(state)
    }

    async fn json_body(resp: axum::response::Response) -> anyhow::Result<Value> {
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    async fn authed_json(
        app: Router,
        method: &str,
        uri: String,
        token: &str,
        org_id: Uuid,
        body: Option<Value>,
    ) -> anyhow::Result<(StatusCode, Value)> {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", format!("Bearer {token}"))
            .header("x-organization-id", org_id.to_string());
        let req = if let Some(body) = body {
            builder = builder.header("content-type", "application/json");
            builder.body(Body::from(serde_json::to_vec(&body)?))?
        } else {
            builder.body(Body::empty())?
        };
        let resp = ServiceExt::oneshot(app, req).await?;
        let status = resp.status();
        let json = json_body(resp).await.unwrap_or(Value::Null);
        Ok((status, json))
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 019)"]
    async fn db_reply_creates_notification_for_parent_author() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_two_members(&state, &config).await?;
        let channel_id = insert_channel(&state, seed.workspace.id, seed.org.id, "general").await?;
        let app = app(state);

        // A posts root message
        let (status, root) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.a.token,
            seed.org.id,
            Some(json!({ "content": "root by a" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "root post: {status} {root}");
        let root_id = root["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing root id: {root}"))?
            .to_string();

        // B replies to A
        let (status, reply) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.b.token,
            seed.org.id,
            Some(json!({ "content": "reply by b", "thread_id": root_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "reply post: {status} {reply}"
        );
        let reply_id = reply["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing reply id: {reply}"))?
            .to_string();

        // A receives Reply notification
        let (status, notifs) = authed_json(
            app.clone(),
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.a.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list notifs: {status} {notifs}");
        let arr = notifs
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {notifs}"))?;
        anyhow::ensure!(
            arr.iter().any(|n| n["event_type"] == "Reply"
                && n["target_id"] == reply_id
                && n["is_read"] == false),
            "reply notification for parent author missing: {notifs}"
        );

        // B (actor) should not get self-notification for replying to A
        let (status, notifs_b) = authed_json(
            app,
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.b.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list b: {status} {notifs_b}");
        let arr_b = notifs_b.as_array().cloned().unwrap_or_default();
        anyhow::ensure!(
            !arr_b
                .iter()
                .any(|n| n["event_type"] == "Reply" && n["target_id"] == reply_id),
            "actor must not receive reply notification: {notifs_b}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 019)"]
    async fn db_self_reply_does_not_create_notification() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_two_members(&state, &config).await?;
        let channel_id = insert_channel(&state, seed.workspace.id, seed.org.id, "general").await?;
        let app = app(state);

        let (status, root) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.a.token,
            seed.org.id,
            Some(json!({ "content": "my root" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "root: {status} {root}");
        let root_id = root["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing root id"))?;

        let (status, reply) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.a.token,
            seed.org.id,
            Some(json!({ "content": "self reply", "thread_id": root_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "self reply: {status} {reply}"
        );

        let (status, notifs) = authed_json(
            app,
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.a.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {notifs}");
        let arr = notifs.as_array().cloned().unwrap_or_default();
        anyhow::ensure!(
            arr.iter().all(|n| n["event_type"] != "Reply"),
            "self-reply must not create Reply notification: {notifs}"
        );
        Ok(())
    }

    fn app_tasks_notifications(state: AppState) -> Router {
        Router::new()
            .nest("/tasks", create_tasks_router())
            .nest("/notifications", create_notifications_router())
            .with_state(state)
    }

    async fn seed_three_members(
        state: &AppState,
        config: &Config,
    ) -> anyhow::Result<(Seed, SeedUser)> {
        let base = seed_two_members(state, config).await?;
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());

        let role = role_repo
            .find_by_organization_id(base.org.id)
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("missing role"))?;
        let user = user_repo
            .create(User::new(
                &format!("notif-c-{uniq}@example.test"),
                "Notif Test User C",
            ))
            .await?;
        let _ = membership_repo
            .create(Membership::new(user.id, base.org.id, role.id))
            .await?;
        let jti = format!("jti-c-{}", Uuid::now_v7());
        let now = Utc::now();
        let _ = session_repo
            .create(Session {
                id: Uuid::now_v7(),
                user_id: user.id,
                organization_id: base.org.id,
                jti: jti.clone(),
                refresh_token_id: None,
                id_token_hint: None,
                client_ip: None,
                user_agent: None,
                expires_at: now + Duration::seconds(3600),
                last_activity_at: now,
                is_active: true,
                created_at: now,
                updated_at: now,
            })
            .await?;
        let token = jwt::encode_token(
            &FloraClaims::new(
                user.id,
                jti,
                base.org.id,
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        Ok((base, SeedUser { user, token }))
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 020)"]
    #[expect(
        clippy::too_many_lines,
        reason = "020 DB-gated contract exercises create/self/no-op/reassign assignment flows end-to-end"
    )]
    async fn db_task_assignment_creates_notification_and_guards() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (seed, c) = seed_three_members(&state, &config).await?;
        let app = app_tasks_notifications(state);
        let b_id = seed.b.user.id.to_string();

        // A creates task assigned to B -> B notified
        let (status, task) = authed_json(
            app.clone(),
            "POST",
            "/tasks".to_string(),
            &seed.a.token,
            seed.org.id,
            Some(json!({
                "title": "Assigned task",
                "workspace_id": seed.workspace.id,
                "assignee_id": b_id,
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "create task: {status} {task}"
        );
        let task_id = task["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing task id: {task}"))?
            .to_string();

        let (status, notifs_b) = authed_json(
            app.clone(),
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.b.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list b: {status} {notifs_b}");
        let arr_b = notifs_b.as_array().cloned().unwrap_or_default();
        anyhow::ensure!(
            arr_b.iter().any(|n| n["event_type"] == "Assignment"
                && n["target_id"] == task_id
                && n["is_read"] == false),
            "assignee should receive Assignment notification: {notifs_b}"
        );

        let (status, notifs_a) = authed_json(
            app.clone(),
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.a.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list a: {status} {notifs_a}");
        let arr_a = notifs_a.as_array().cloned().unwrap_or_default();
        anyhow::ensure!(
            arr_a.iter().all(|n| n["event_type"] != "Assignment"),
            "actor must not receive assignment notification: {notifs_a}"
        );

        // no-op update (same assignee provided) must not duplicate
        let (status, updated) = authed_json(
            app.clone(),
            "PATCH",
            format!("/tasks/{task_id}"),
            &seed.a.token,
            seed.org.id,
            Some(json!({ "assignee_id": b_id, "title": "Assigned task renamed" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "noop update: {status} {updated}");
        let (status, notifs_b2) = authed_json(
            app.clone(),
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.b.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list b2: {status} {notifs_b2}");
        let assign_count_b = notifs_b2
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|n| n["event_type"] == "Assignment" && n["target_id"] == task_id)
            .count();
        anyhow::ensure!(
            assign_count_b == 1,
            "no-op assignment update must not duplicate notification: {notifs_b2}"
        );

        // reassign to C -> C notified
        let c_id = c.user.id.to_string();
        let (status, reassigned) = authed_json(
            app.clone(),
            "PATCH",
            format!("/tasks/{task_id}"),
            &seed.a.token,
            seed.org.id,
            Some(json!({ "assignee_id": c_id })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "reassign: {status} {reassigned}");
        let (status, notifs_c) = authed_json(
            app.clone(),
            "GET",
            "/notifications?limit=20".to_string(),
            &c.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list c: {status} {notifs_c}");
        let arr_c = notifs_c.as_array().cloned().unwrap_or_default();
        anyhow::ensure!(
            arr_c
                .iter()
                .any(|n| n["event_type"] == "Assignment" && n["target_id"] == task_id),
            "new assignee should receive Assignment notification: {notifs_c}"
        );

        // self-assignment on create must not notify actor
        let (status, self_task) = authed_json(
            app.clone(),
            "POST",
            "/tasks".to_string(),
            &seed.a.token,
            seed.org.id,
            Some(json!({
                "title": "Self assigned",
                "workspace_id": seed.workspace.id,
                "assignee_id": seed.a.user.id.to_string(),
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "self task: {status} {self_task}"
        );
        let self_task_id = self_task["id"].as_str().unwrap_or_default().to_string();
        let (status, notifs_a_self) = authed_json(
            app,
            "GET",
            "/notifications?limit=50".to_string(),
            &seed.a.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "list a self: {status} {notifs_a_self}"
        );
        let arr_a_self = notifs_a_self.as_array().cloned().unwrap_or_default();
        anyhow::ensure!(
            arr_a_self
                .iter()
                .all(|n| !(n["event_type"] == "Assignment" && n["target_id"] == self_task_id)),
            "self-assignment must not create Assignment notification: {notifs_a_self}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 021)"]
    #[expect(
        clippy::too_many_lines,
        reason = "021 DB-gated contract verifies unassign, dedup, and preserve flows end-to-end"
    )]
    async fn db_task_unassign_no_notification_and_unread_dedup() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_two_members(&state, &config).await?;
        let app = Router::new()
            .nest("/tasks", create_tasks_router())
            .nest("/notifications", create_notifications_router())
            .with_state(state.clone());

        // create unassigned task, then assign to B -> B notified
        let (status, created) = authed_json(
            app.clone(),
            "POST",
            "/tasks".to_string(),
            &seed.a.token,
            seed.org.id,
            Some(json!({
                "title": "Unassign flow",
                "workspace_id": seed.workspace.id,
            })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "create: {status} {created}");
        let task_id = created["id"].as_str().unwrap_or_default().to_string();
        anyhow::ensure!(
            created["assignee_id"].is_null(),
            "initial assignee should be null: {created}"
        );

        let b_id = seed.b.user.id.to_string();
        let (status, assigned) = authed_json(
            app.clone(),
            "PATCH",
            format!("/tasks/{task_id}"),
            &seed.a.token,
            seed.org.id,
            Some(json!({ "assignee_id": b_id })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "assign: {status} {assigned}");
        anyhow::ensure!(
            assigned["assignee_id"].as_str() == Some(seed.b.user.id.to_string().as_str()),
            "assignee should be B: {assigned}"
        );

        let (status, notifs_b) = authed_json(
            app.clone(),
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.b.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list b: {status} {notifs_b}");
        let arr_b = notifs_b.as_array().cloned().unwrap_or_default();
        let b_assign_count = arr_b
            .iter()
            .filter(|n| n["event_type"] == "Assignment" && n["target_id"] == task_id)
            .count();
        anyhow::ensure!(
            b_assign_count == 1,
            "initial assignment should notify B once: {notifs_b}"
        );

        // 021 dedup guard: re-send effective same assignment transition is no-op in normal flow,
        // and explicit repeat via assign->unassign->assign while unread should not duplicate.
        let (status, unassigned) = authed_json(
            app.clone(),
            "PATCH",
            format!("/tasks/{task_id}"),
            &seed.a.token,
            seed.org.id,
            Some(json!({ "assignee_id": Value::Null })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "unassign: {status} {unassigned}");
        anyhow::ensure!(
            unassigned["assignee_id"].is_null(),
            "assignee must be cleared on explicit null: {unassigned}"
        );

        let (status, notifs_b_after_unassign) = authed_json(
            app.clone(),
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.b.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "list b after unassign: {status} {notifs_b_after_unassign}"
        );
        let b_after_unassign = notifs_b_after_unassign
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter(|n| n["event_type"] == "Assignment" && n["target_id"] == task_id)
            .count();
        anyhow::ensure!(
            b_after_unassign == 1,
            "unassign must not create Assignment notification: {notifs_b_after_unassign}"
        );

        // assign B again while previous unread Assignment exists -> dedup guard suppresses duplicate
        let (status, reassigned) = authed_json(
            app.clone(),
            "PATCH",
            format!("/tasks/{task_id}"),
            &seed.a.token,
            seed.org.id,
            Some(json!({ "assignee_id": b_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "reassign to B: {status} {reassigned}"
        );
        let (status, notifs_b_after_dedup) = authed_json(
            app.clone(),
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.b.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "list b after dedup: {status} {notifs_b_after_dedup}"
        );
        let b_after_dedup = notifs_b_after_dedup
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter(|n| n["event_type"] == "Assignment" && n["target_id"] == task_id)
            .count();
        anyhow::ensure!(
            b_after_dedup == 1,
            "unread Assignment dedup guard must prevent duplicate: {notifs_b_after_dedup}"
        );

        // omitted assignee_id in PATCH must preserve current assignee (no-op, no duplicate)
        let (status, preserved) = authed_json(
            app.clone(),
            "PATCH",
            format!("/tasks/{task_id}"),
            &seed.a.token,
            seed.org.id,
            Some(json!({ "title": "Unassign flow renamed" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "omit assignee patch: {status} {preserved}"
        );
        anyhow::ensure!(
            preserved["assignee_id"].as_str() == Some(seed.b.user.id.to_string().as_str()),
            "omitted assignee_id must preserve assignee: {preserved}"
        );
        let (status, notifs_b_final) = authed_json(
            app,
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.b.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "list b final: {status} {notifs_b_final}"
        );
        let b_final = notifs_b_final
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter(|n| n["event_type"] == "Assignment" && n["target_id"] == task_id)
            .count();
        anyhow::ensure!(
            b_final == 1,
            "omit/no-op patch must not create duplicate Assignment notification: {notifs_b_final}"
        );

        Ok(())
    }

    /// 022: the DB-enforced partial unique index + `ON CONFLICT DO NOTHING` insert must
    /// make notification creation idempotent for duplicate unread `(user,type,target)`
    /// signals. Suppression is returned as `None`, not an error, and the unread-only
    /// scope allows a fresh notification once the previous one is marked as read.
    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 022)"]
    async fn db_notification_create_is_idempotent_for_unread_dedup() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_two_members(&state, &config).await?;
        let repo = PgNotificationRepository::new((*state.db_pool).clone());
        let target_id = Uuid::now_v7();

        let make_notification = || {
            Notification::new(
                seed.org.id,
                seed.b.user.id,
                NotificationType::Assignment,
                target_id,
                None,
            )
        };

        // First insert creates the notification.
        let first = repo.create(make_notification()).await?;
        let first =
            first.ok_or_else(|| anyhow::anyhow!("first insert must create a notification"))?;

        // A duplicate unread signal for the same (user,type,target) is suppressed (race-safe).
        let duplicate = repo.create(make_notification()).await?;
        anyhow::ensure!(
            duplicate.is_none(),
            "duplicate unread notification must be suppressed by the DB-enforced dedup"
        );

        // Unread-only scope: after the first is read, a fresh unread notification is allowed.
        repo.mark_as_read(first.id).await?;
        let after_read = repo.create(make_notification()).await?;
        anyhow::ensure!(
            after_read.is_some(),
            "a new unread notification must be allowed after the previous one was read"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 117)"]
    #[expect(
        clippy::too_many_lines,
        reason = "117 DB-gated contract verifies multi-org isolation, target_url, cross-org 404, and POST /read-all"
    )]
    async fn db_notifications_org_scoped_target_url_and_read_all() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_two_members(&state, &config).await?;
        let uniq = Uuid::now_v7().simple().to_string();

        let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let notif_repo = PgNotificationRepository::new((*state.db_pool).clone());

        // Seed Org B with seed.a.user also as a member and an active Org B session
        let org_b = org_repo
            .create(Organization::new(
                &format!("NotifOrgB {uniq}"),
                &format!("notiforg-b-{uniq}"),
            ))
            .await?;
        let role_b = role_repo.create(Role::new(org_b.id, "Member")).await?;
        let _ = membership_repo
            .create(Membership::new(seed.a.user.id, org_b.id, role_b.id))
            .await?;
        let jti_b = format!("jti-a-orgb-{}", Uuid::now_v7());
        let now = Utc::now();
        let _ = session_repo
            .create(Session {
                id: Uuid::now_v7(),
                user_id: seed.a.user.id,
                organization_id: org_b.id,
                jti: jti_b.clone(),
                refresh_token_id: None,
                id_token_hint: None,
                client_ip: None,
                user_agent: None,
                expires_at: now + Duration::seconds(3600),
                last_activity_at: now,
                is_active: true,
                created_at: now,
                updated_at: now,
            })
            .await?;
        let token_a_org_b = jwt::encode_token(
            &FloraClaims::new(
                seed.a.user.id,
                jti_b,
                org_b.id,
                &seed.a.user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );

        let primary_notif = notif_repo
            .create(Notification::new(
                seed.org.id,
                seed.a.user.id,
                NotificationType::TaskCompleted,
                Uuid::now_v7(),
                Some("/tasks".to_string()),
            ))
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected Org A notification"))?;

        let secondary_notif = notif_repo
            .create(Notification::new(
                org_b.id,
                seed.a.user.id,
                NotificationType::FileShare,
                Uuid::now_v7(),
                Some("/files".to_string()),
            ))
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected Org B notification"))?;

        let app = app(state.clone());
        let primary_id = primary_notif.id.to_string();
        let secondary_id = secondary_notif.id.to_string();

        // 1. GET /notifications in Org A returns only Org A notification and includes target_url
        let (status, list_a) = authed_json(
            app.clone(),
            "GET",
            "/notifications?limit=20".to_string(),
            &seed.a.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list Org A: {status} {list_a}");
        let arr_a = list_a
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {list_a}"))?;
        anyhow::ensure!(arr_a.len() == 1, "expected 1 Org A notif: {list_a}");
        anyhow::ensure!(
            arr_a[0]["id"] == primary_id && arr_a[0]["target_url"] == "/tasks",
            "Org A notification mismatch: {list_a}"
        );

        // 2. Cross-org mark_as_read from Org A targeting Org B notification fails closed with 404
        let (status, cross_org_body) = authed_json(
            app.clone(),
            "POST",
            format!("/notifications/{secondary_id}/read"),
            &seed.a.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "cross-org mark_as_read must return 404, got {status}: {cross_org_body}"
        );

        // 3. Same-org different user trying to mark seed.a's notification still returns 403
        let (status, cross_user_body) = authed_json(
            app.clone(),
            "POST",
            format!("/notifications/{primary_id}/read"),
            &seed.b.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "cross-user mark_as_read in same org must return 403, got {status}: {cross_user_body}"
        );

        // 4. POST /notifications/read-all in Org A marks Org A read while leaving Org B unread
        let (status, read_all_body) = authed_json(
            app.clone(),
            "POST",
            "/notifications/read-all".to_string(),
            &seed.a.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NO_CONTENT,
            "read-all must return 204, got {status}: {read_all_body}"
        );

        let (status, primary_unread) = authed_json(
            app.clone(),
            "GET",
            "/notifications?unread_only=true&limit=20".to_string(),
            &seed.a.token,
            seed.org.id,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "unread Org A: {status} {primary_unread}"
        );
        let primary_items = primary_unread
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {primary_unread}"))?;
        anyhow::ensure!(
            primary_items.is_empty(),
            "Org A unread list should be empty after read-all: {primary_unread}"
        );

        let (status, secondary_unread) = authed_json(
            app,
            "GET",
            "/notifications?unread_only=true&limit=20".to_string(),
            &token_a_org_b,
            org_b.id,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "unread Org B: {status} {secondary_unread}"
        );
        let secondary_items = secondary_unread
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {secondary_unread}"))?;
        anyhow::ensure!(
            secondary_items.len() == 1
                && secondary_items[0]["id"] == secondary_id
                && secondary_items[0]["is_read"] == false
                && secondary_items[0]["target_url"] == "/files",
            "Org B notification must remain unread after Org A read-all: {secondary_unread}"
        );

        // Fase 0c: the same two-org isolation must hold when reads and writes run
        // on a tenant-bound transaction executor (GUC = Org A), not on the pool.
        let pool: &PgPool = &state.db_pool;
        let user_a = seed.a.user.id;
        let tx_a_notif = notif_repo
            .create(Notification::new(
                seed.org.id,
                user_a,
                NotificationType::TaskCompleted,
                Uuid::now_v7(),
                Some("/tasks".to_string()),
            ))
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected tenant Org A notification"))?;
        let tx_b_notif = notif_repo
            .create(Notification::new(
                org_b.id,
                user_a,
                NotificationType::FileShare,
                Uuid::now_v7(),
                Some("/files".to_string()),
            ))
            .await?
            .ok_or_else(|| anyhow::anyhow!("expected tenant Org B notification"))?;

        let mut tenant_a = begin_tenant(pool, seed.org.id).await?;
        let guc_org = sqlx::query_scalar::<_, String>(
            "SELECT current_setting('app.current_organization_id', true)",
        )
        .fetch_one(tenant_a.executor())
        .await?;
        anyhow::ensure!(
            guc_org == seed.org.id.to_string(),
            "tenant GUC must be bound to Org A {}: {guc_org}",
            seed.org.id
        );
        let member =
            ensure_user_in_org_in_tx(&state, tenant_a.executor(), seed.org.id, user_a).await;
        anyhow::ensure!(member.is_ok(), "member guard in tenant tx: {member:?}");

        let page_a = PgNotificationRepository::find_by_user_and_organization_in_tx(
            tenant_a.executor(),
            user_a,
            seed.org.id,
            &Pagination {
                limit: 20,
                offset: 0,
            },
        )
        .await?;
        let unread_a = PgNotificationRepository::find_unread_by_user_and_organization_in_tx(
            tenant_a.executor(),
            user_a,
            seed.org.id,
            &Pagination {
                limit: 20,
                offset: 0,
            },
        )
        .await?;
        let page_ids: Vec<Uuid> = page_a.items.iter().map(|n| n.id).collect();
        let unread_ids: Vec<Uuid> = unread_a.items.iter().map(|n| n.id).collect();
        anyhow::ensure!(
            page_ids.contains(&tx_a_notif.id) && !page_ids.contains(&tx_b_notif.id),
            "Org A tenant listing leaked Org B notification {}: {page_ids:?}",
            tx_b_notif.id
        );
        anyhow::ensure!(
            unread_ids.contains(&tx_a_notif.id)
                && !unread_ids.contains(&tx_b_notif.id)
                && !unread_ids.contains(&secondary_notif.id),
            "Org A unread tenant listing leaked Org B notification {}: {unread_ids:?}",
            tx_b_notif.id
        );

        let own_found =
            PgNotificationRepository::find_by_id_in_tx(tenant_a.executor(), tx_a_notif.id).await?;
        anyhow::ensure!(
            own_found
                .as_ref()
                .is_some_and(|n| n.id == tx_a_notif.id && n.organization_id == seed.org.id),
            "Org A notification must be visible via find_by_id_in_tx: {own_found:?}"
        );
        let foreign_found =
            PgNotificationRepository::find_by_id_in_tx(tenant_a.executor(), tx_b_notif.id).await?;
        anyhow::ensure!(
            foreign_found
                .as_ref()
                .is_none_or(|n| n.organization_id != seed.org.id),
            "Org B notification must not resolve as Org A via find_by_id_in_tx: {foreign_found:?}"
        );

        // The repository point lookup is deliberately unscoped (the route applies
        // the org check); assert the tenant GUC itself hides Org B on this executor.
        let tenant_sees_own = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (
                 SELECT 1 FROM notifications
                 WHERE id = $1
                   AND organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid
             )",
        )
        .bind(tx_a_notif.id)
        .fetch_one(tenant_a.executor())
        .await?;
        let tenant_sees_foreign = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (
                 SELECT 1 FROM notifications
                 WHERE id = $1
                   AND organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid
             )",
        )
        .bind(tx_b_notif.id)
        .fetch_one(tenant_a.executor())
        .await?;
        anyhow::ensure!(tenant_sees_own, "tenant GUC must see Org A notification");
        anyhow::ensure!(
            !tenant_sees_foreign,
            "tenant GUC bound to Org A must not see Org B notification {}",
            tx_b_notif.id
        );

        PgNotificationRepository::mark_all_as_read_in_organization_in_tx(
            tenant_a.executor(),
            user_a,
            seed.org.id,
        )
        .await?;
        tenant_a.reassert().await?;
        tenant_a.commit().await?;

        let mut verify_a = begin_tenant(pool, seed.org.id).await?;
        let after_a = PgNotificationRepository::find_by_user_and_organization_in_tx(
            verify_a.executor(),
            user_a,
            seed.org.id,
            &Pagination {
                limit: 20,
                offset: 0,
            },
        )
        .await?;
        anyhow::ensure!(
            after_a
                .items
                .iter()
                .find(|n| n.id == tx_a_notif.id)
                .is_some_and(|n| n.is_read),
            "Org A notification must be read after mark_all_as_read_in_tx: {after_a:?}"
        );
        verify_a.rollback().await?;

        let mut verify_b = begin_tenant(pool, org_b.id).await?;
        let after_b = PgNotificationRepository::find_by_user_and_organization_in_tx(
            verify_b.executor(),
            user_a,
            org_b.id,
            &Pagination {
                limit: 20,
                offset: 0,
            },
        )
        .await?;
        anyhow::ensure!(
            after_b
                .items
                .iter()
                .find(|n| n.id == tx_b_notif.id)
                .is_some_and(|n| !n.is_read),
            "Org B notification must remain unread after Org A read-all: {after_b:?}"
        );
        verify_b.rollback().await?;
        Ok(())
    }
}
