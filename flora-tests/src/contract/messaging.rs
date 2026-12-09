//! Contract tests for messaging endpoints.

#[cfg(test)]
mod db_messaging {
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode},
    };
    use chrono::{Duration, Utc};
    use flora_api::{
        routes::channels::create_channels_router,
        state::{AppState, oidc_transactions::OidcTransactionStore},
    };
    use flora_core::{
        config::Config,
        models::{Membership, Message, Organization, Role, Session, User, Workspace},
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
        let user_repo: Arc<dyn UserRepository + Send + Sync> =
            Arc::new(PgUserRepository::new(pool.clone()));
        let _user_repo = user_repo;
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

    struct Seed {
        user: User,
        org: Organization,
        workspace: Workspace,
        token: String,
    }

    async fn seed_member(state: &AppState, config: &Config) -> anyhow::Result<Seed> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());

        let user = user_repo
            .create(User::new(
                &format!("msg-{uniq}@example.test"),
                "Messaging Test User",
            ))
            .await?;
        let org = org_repo
            .create(Organization::new(
                &format!("MsgOrg {uniq}"),
                &format!("msgorg-{uniq}"),
            ))
            .await?;
        let mut role = Role::new(org.id, "Member");
        role.permissions = json!(["channel:write", "message:write", "message:edit"]);
        let role = role_repo.create(role).await?;
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
            .await?;
        let workspace = workspace_repo
            .create(Workspace::new(org.id, &format!("WS {uniq}"), None))
            .await?;

        let jti = format!("jti-{}", Uuid::now_v7());
        let now = Utc::now();
        let _ = session_repo
            .create(Session {
                id: Uuid::now_v7(),
                user_id: user.id,
                organization_id: org.id,
                jti: jti.clone(),
                refresh_token_id: None,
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

        Ok(Seed {
            user,
            org,
            workspace,
            token,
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

    fn channels_app(state: AppState) -> Router {
        Router::new()
            .nest("/channels", create_channels_router())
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
        body: Option<Value>,
    ) -> anyhow::Result<(StatusCode, Value)> {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", format!("Bearer {token}"));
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
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 013)"]
    async fn db_channel_and_message_rest_slice() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let app = channels_app(state.clone());

        // List empty
        let (status, body) = authed_json(
            app.clone(),
            "GET",
            format!("/channels?workspace_id={}", seed.workspace.id),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list empty: {status} {body}");
        anyhow::ensure!(
            body.as_array().is_some_and(Vec::is_empty),
            "expected empty list: {body}"
        );

        // Create channel via raw SQL to avoid sqlx enum-mapping ambiguity in this env.
        let channel_id = insert_channel(&state, seed.workspace.id, seed.org.id, "general").await?;

        // List shows channel
        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/channels?workspace_id={}", seed.workspace.id),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        let arr = listed
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {listed}"))?;
        anyhow::ensure!(
            arr.iter()
                .any(|c| c["id"] == channel_id.to_string().as_str()),
            "channel not listed: {listed}"
        );

        // Post root message
        let (status, root) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            Some(json!({ "content": "hello root" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "post root: {status} {root}");
        let root_id = root["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing message id: {root}"))?
            .to_string();
        anyhow::ensure!(
            root["thread_id"].is_null(),
            "root thread_id should be null: {root}"
        );
        anyhow::ensure!(root["sender_id"] == seed.user.id.to_string());

        // Post threaded reply
        let (status, reply) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            Some(json!({ "content": "reply", "thread_id": root_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "post reply: {status} {reply}"
        );
        anyhow::ensure!(
            reply["thread_id"] == root_id,
            "thread_id not persisted: {reply}"
        );

        // List messages
        let (status, msgs) = authed_json(
            app.clone(),
            "GET",
            format!("/channels/{channel_id}/messages?limit=50"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list msgs: {status} {msgs}");
        let arr = msgs
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {msgs}"))?;
        anyhow::ensure!(
            arr.iter().any(|m| m["id"] == root_id),
            "root missing: {msgs}"
        );
        anyhow::ensure!(
            arr.iter().any(|m| m["thread_id"] == root_id),
            "thread reply missing: {msgs}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 013)"]
    async fn db_message_path_mismatch_rejected() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let ch1 = insert_channel(&state, seed.workspace.id, seed.org.id, "ch1").await?;
        let ch2 = insert_channel(&state, seed.workspace.id, seed.org.id, "ch2").await?;

        let app = channels_app(state);
        let (status, root) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{ch1}/messages"),
            &seed.token,
            Some(json!({ "content": "in ch1" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "post: {status} {root}");
        let msg_id = root["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing id: {root}"))?;

        let (status, _body) = authed_json(
            app,
            "PATCH",
            format!("/channels/{ch2}/messages/{msg_id}"),
            &seed.token,
            Some(json!({ "content": "hijack" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND || status == StatusCode::FORBIDDEN,
            "expected path mismatch rejection, got {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 013)"]
    async fn db_cross_org_channel_access_forbidden() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let foreign = insert_channel(&state, seed_b.workspace.id, seed_b.org.id, "foreign").await?;

        let app = channels_app(state.clone());
        let (status, _body) = authed_json(
            app,
            "GET",
            format!("/channels/{foreign}/messages"),
            &seed_a.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
            "expected cross-org rejection, got {status}"
        );

        // Phase 0d: the tenant GUC is transaction-local. Binding it must not leak
        // outside the transaction nor survive the commit on a pooled connection.
        let org_a_text = seed_a.org.id.to_string();
        let mut tenant = begin_tenant(&state.db_pool, seed_a.org.id).await?;
        let bound = sqlx::query_scalar::<_, String>(
            "SELECT current_setting('app.current_organization_id', true)",
        )
        .fetch_one(tenant.executor())
        .await?;
        anyhow::ensure!(
            bound == org_a_text,
            "tenant GUC must be bound to Org A {org_a_text}: {bound}"
        );

        tenant.reassert().await?;
        let reasserted = sqlx::query_scalar::<_, String>(
            "SELECT current_setting('app.current_organization_id', true)",
        )
        .fetch_one(tenant.executor())
        .await?;
        anyhow::ensure!(
            reasserted == org_a_text,
            "reasserted tenant GUC must stay on Org A {org_a_text}: {reasserted}"
        );

        tenant.commit().await?;

        // The connection may return to the pool asynchronously; give the pool a
        // chance to settle, then drain every idle connection while holding them
        // so no checkout can observe a different one.
        for _ in 0..5 {
            tokio::task::yield_now().await;
        }
        let mut verified = 0_usize;
        let mut held = Vec::new();
        while let Some(mut conn) = state.db_pool.try_acquire() {
            let residual = sqlx::query_scalar::<_, Option<String>>(
                "SELECT current_setting('app.current_organization_id', true)",
            )
            .fetch_one(&mut *conn)
            .await?;
            let clean = residual.as_deref().unwrap_or_default().is_empty();
            anyhow::ensure!(clean, "tenant GUC leaked after commit: {residual:?}");
            held.push(conn);
            verified += 1;
        }
        anyhow::ensure!(
            verified > 0,
            "no pooled connection available for the post-commit GUC leak check"
        );
        drop(held);

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 015)"]
    async fn db_message_catch_up_after_cursor() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let channel_id = insert_channel(&state, seed.workspace.id, seed.org.id, "catchup").await?;
        let app = channels_app(state);

        let (status, m1) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            Some(json!({ "content": "first" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "post m1: {status} {m1}");
        let m1_id = m1["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing m1 id"))?;

        let (status, m2) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            Some(json!({ "content": "second" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "post m2: {status} {m2}");
        let m2_id = m2["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing m2 id"))?;

        let (status, m3) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            Some(json!({ "content": "third" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "post m3: {status} {m3}");
        let m3_id = m3["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing m3 id"))?;

        let (status, after) = authed_json(
            app,
            "GET",
            format!("/channels/{channel_id}/messages?after={m1_id}&limit=50"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "catch-up: {status} {after}");
        let arr = after
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array: {after}"))?;
        anyhow::ensure!(
            arr.len() >= 2,
            "expected >=2 messages after cursor: {after}"
        );
        anyhow::ensure!(
            arr[0]["id"] == m2_id,
            "expected m2 first in ASC catch-up: {after}"
        );
        anyhow::ensure!(
            arr[1]["id"] == m3_id,
            "expected m3 second in ASC catch-up: {after}"
        );
        anyhow::ensure!(
            arr.iter().all(|m| m["id"] != m1_id),
            "cursor message must be excluded: {after}"
        );

        Ok(())
    }

    async fn seed_second_member_blank_name(
        state: &AppState,
        config: &Config,
        org_id: Uuid,
        role_id: Uuid,
        uniq: &str,
    ) -> anyhow::Result<(User, String)> {
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let user = user_repo
            .create(User::new(&format!("blank-{uniq}@example.test"), "   "))
            .await?;
        let _ = membership_repo
            .create(Membership::new(user.id, org_id, role_id))
            .await?;
        let jti = format!("jti-b-{}", Uuid::now_v7());
        let now = Utc::now();
        let _ = session_repo
            .create(Session {
                id: Uuid::now_v7(),
                user_id: user.id,
                organization_id: org_id,
                jti: jti.clone(),
                refresh_token_id: None,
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
                org_id,
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        Ok((user, token))
    }

    /// Seeds an actor in an existing org with explicit role permissions (181).
    async fn seed_actor(
        state: &AppState,
        config: &Config,
        org_id: Uuid,
        permissions: Value,
    ) -> anyhow::Result<(User, String)> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let user = user_repo
            .create(User::new(
                &format!("actor181-{uniq}@example.test"),
                "Actor 181",
            ))
            .await?;
        let mut role = Role::new(org_id, "Actor181");
        role.permissions = permissions;
        let role = role_repo.create(role).await?;
        let _ = membership_repo
            .create(Membership::new(user.id, org_id, role.id))
            .await?;
        let jti = format!("jti-181-{}", Uuid::now_v7());
        let now = Utc::now();
        let _ = session_repo
            .create(Session {
                id: Uuid::now_v7(),
                user_id: user.id,
                organization_id: org_id,
                jti: jti.clone(),
                refresh_token_id: None,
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
                org_id,
                &user.email,
                config.app.session_ttl_secs,
            ),
            &config.app.jwt_secret,
        );
        Ok((user, token))
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 116)"]
    async fn db_messages_include_author_display_name_across_post_list_and_catchup()
    -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let roles = PgRoleRepository::new((*state.db_pool).clone())
            .find_by_organization_id(seed.org.id)
            .await?;
        let role_id = roles
            .first()
            .ok_or_else(|| anyhow::anyhow!("missing org role"))?
            .id;
        let uniq = Uuid::now_v7().simple().to_string();
        let (user_b, token_b) =
            seed_second_member_blank_name(&state, &config, seed.org.id, role_id, &uniq).await?;
        let channel_id = insert_channel(&state, seed.workspace.id, seed.org.id, "authors").await?;
        let app = channels_app(state);

        // User A posts -> sender_name uses display_name, no secret user fields leak
        let (s1, m1) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            Some(json!({ "content": "msg a" })),
        )
        .await?;
        anyhow::ensure!(s1 == StatusCode::CREATED, "post a: {s1} {m1}");
        anyhow::ensure!(
            m1["sender_name"] == "Messaging Test User",
            "m1 author: {m1}"
        );
        anyhow::ensure!(
            m1.get("password_hash").is_none() && m1.get("oidc_subject").is_none(),
            "secret fields leaked: {m1}"
        );
        let m1_id = m1["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing m1 id"))?;

        // User B with blank display_name -> falls back to trimmed email
        let (s2, m2) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &token_b,
            Some(json!({ "content": "msg b" })),
        )
        .await?;
        anyhow::ensure!(s2 == StatusCode::CREATED, "post b: {s2} {m2}");
        anyhow::ensure!(m2["sender_name"] == user_b.email, "m2 fallback: {m2}");

        // Batch GET list includes both author names
        let (s_list, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/channels/{channel_id}/messages?limit=50"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(s_list == StatusCode::OK, "list: {s_list} {listed}");
        let items = listed
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array"))?;
        anyhow::ensure!(
            items
                .iter()
                .any(|m| m["sender_name"] == "Messaging Test User")
                && items.iter().any(|m| m["sender_name"] == user_b.email),
            "batch author resolution incomplete: {listed}"
        );

        // Catch-up ?after= includes author identity
        let (s_after, after) = authed_json(
            app.clone(),
            "GET",
            format!("/channels/{channel_id}/messages?after={m1_id}&limit=50"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(s_after == StatusCode::OK, "after: {s_after} {after}");
        let after_items = after
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array"))?;
        anyhow::ensure!(
            after_items.len() == 1 && after_items[0]["sender_name"] == user_b.email,
            "catch-up author mismatch: {after}"
        );

        // PATCH preserves sender_name
        let (s_patch, patched) = authed_json(
            app,
            "PATCH",
            format!("/channels/{channel_id}/messages/{m1_id}"),
            &seed.token,
            Some(json!({ "content": "msg a edited" })),
        )
        .await?;
        anyhow::ensure!(s_patch == StatusCode::OK, "patch: {s_patch} {patched}");
        anyhow::ensure!(
            patched["sender_name"] == "Messaging Test User" && patched["is_edited"] == true,
            "patch lost sender_name: {patched}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 141)"]
    async fn db_messages_hide_cross_org_sender_name() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let channel_id =
            insert_channel(&state, seed_a.workspace.id, seed_a.org.id, "cross-org").await?;
        let app = channels_app(state.clone());

        let (s_post, posted) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed_a.token,
            Some(json!({ "content": "in-org message" })),
        )
        .await?;
        anyhow::ensure!(s_post == StatusCode::CREATED, "post: {s_post} {posted}");
        anyhow::ensure!(
            posted["sender_name"] == seed_a.user.display_name,
            "in-org author unresolved: {posted}"
        );
        let normal_id = posted["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing posted id"))?
            .to_string();

        // Legacy row written directly, bypassing the API membership checks.
        let legacy = Message::new(
            channel_id,
            seed_a.org.id,
            seed_b.user.id,
            "legacy cross-org",
        );
        let legacy_id = legacy.id;
        let mut tx = state.db_pool.begin().await?;
        let _legacy_saved = PgMessageRepository::create_in_tx(&mut tx, &legacy).await?;
        tx.commit().await?;

        let legacy_id_str = legacy_id.to_string();
        let user_b_id_str = seed_b.user.id.to_string();

        let (s_list, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/channels/{channel_id}/messages?limit=50"),
            &seed_a.token,
            None,
        )
        .await?;
        anyhow::ensure!(s_list == StatusCode::OK, "list: {s_list} {listed}");
        let items = listed
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array"))?;
        let legacy_listed = items
            .iter()
            .find(|m| m["id"].as_str() == Some(legacy_id_str.as_str()))
            .ok_or_else(|| anyhow::anyhow!("legacy message missing from list: {listed}"))?;
        anyhow::ensure!(
            legacy_listed["sender_id"].as_str() == Some(user_b_id_str.as_str()),
            "legacy sender_id mismatch: {legacy_listed}"
        );
        anyhow::ensure!(
            legacy_listed["sender_name"].is_null() && legacy_listed["sender_avatar_url"].is_null(),
            "cross-org author leaked: {legacy_listed}"
        );
        let normal_listed = items
            .iter()
            .find(|m| m["id"].as_str() == Some(normal_id.as_str()))
            .ok_or_else(|| anyhow::anyhow!("normal message missing from list: {listed}"))?;
        anyhow::ensure!(
            normal_listed["sender_name"] == seed_a.user.display_name,
            "in-org author unresolved: {normal_listed}"
        );

        // Catch-up window keeps the same suppression for the legacy row.
        let (s_after, after) = authed_json(
            app,
            "GET",
            format!("/channels/{channel_id}/messages?after={normal_id}&limit=50"),
            &seed_a.token,
            None,
        )
        .await?;
        anyhow::ensure!(s_after == StatusCode::OK, "after: {s_after} {after}");
        let after_items = after
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("expected array"))?;
        let legacy_after = after_items
            .iter()
            .find(|m| m["id"].as_str() == Some(legacy_id_str.as_str()))
            .ok_or_else(|| anyhow::anyhow!("legacy missing from catch-up: {after}"))?;
        anyhow::ensure!(
            legacy_after["sender_name"].is_null() && legacy_after["sender_avatar_url"].is_null(),
            "catch-up leaked cross-org author: {legacy_after}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 145)"]
    async fn db_reply_thread_id_rejects_cross_org_parent() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let ch_a = insert_channel(&state, seed_a.workspace.id, seed_a.org.id, "a").await?;
        let ch_b = insert_channel(&state, seed_b.workspace.id, seed_b.org.id, "b").await?;
        let pool = (*state.db_pool).clone();
        let app = channels_app(state);

        let (status, root_b) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{ch_b}/messages"),
            &seed_b.token,
            Some(json!({ "content": "b root" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "b root: {status} {root_b}");
        let root_b_id = root_b["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing id: {root_b}"))?;

        let (status, _body) = authed_json(
            app,
            "POST",
            format!("/channels/{ch_a}/messages"),
            &seed_a.token,
            Some(json!({ "content": "cross-org reply", "thread_id": root_b_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "expected 422 for cross-org parent, got {status}"
        );

        let leaks: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM messages WHERE channel_id = $1 AND thread_id = $2::uuid",
        )
        .bind(ch_a)
        .bind(root_b_id)
        .fetch_one(&pool)
        .await?;
        anyhow::ensure!(leaks == 0, "cross-org reply persisted ({leaks} rows)");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 145)"]
    async fn db_reply_thread_id_rejects_parent_from_other_channel() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let ch1 = insert_channel(&state, seed.workspace.id, seed.org.id, "ch1").await?;
        let ch2 = insert_channel(&state, seed.workspace.id, seed.org.id, "ch2").await?;
        let pool = (*state.db_pool).clone();
        let app = channels_app(state);

        let (status, root) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{ch1}/messages"),
            &seed.token,
            Some(json!({ "content": "root in ch1" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "root: {status} {root}");
        let root_id = root["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing id: {root}"))?;

        let (status, _body) = authed_json(
            app,
            "POST",
            format!("/channels/{ch2}/messages"),
            &seed.token,
            Some(json!({ "content": "reply in ch2", "thread_id": root_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "expected 422 for cross-channel parent, got {status}"
        );

        let persisted: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM messages WHERE channel_id = $1 AND thread_id = $2::uuid",
        )
        .bind(ch2)
        .bind(root_id)
        .fetch_one(&pool)
        .await?;
        anyhow::ensure!(persisted == 0, "cross-channel reply persisted");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 145)"]
    async fn db_reply_thread_id_rejects_nested_reply() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let channel = insert_channel(&state, seed.workspace.id, seed.org.id, "nested").await?;
        let pool = (*state.db_pool).clone();
        let app = channels_app(state);

        let (status, root) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel}/messages"),
            &seed.token,
            Some(json!({ "content": "root" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "root: {status} {root}");
        let root_id = root["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing id: {root}"))?;

        let (status, reply) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel}/messages"),
            &seed.token,
            Some(json!({ "content": "first reply", "thread_id": root_id })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "reply: {status} {reply}");
        let reply_id = reply["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing reply id: {reply}"))?;

        let (status, _body) = authed_json(
            app,
            "POST",
            format!("/channels/{channel}/messages"),
            &seed.token,
            Some(json!({ "content": "reply to reply", "thread_id": reply_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "expected 422 for nested reply, got {status}"
        );

        let persisted: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM messages WHERE channel_id = $1 AND thread_id = $2::uuid",
        )
        .bind(channel)
        .bind(reply_id)
        .fetch_one(&pool)
        .await?;
        anyhow::ensure!(persisted == 0, "nested reply persisted");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 145)"]
    async fn db_reply_thread_id_rejects_missing_parent() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let channel = insert_channel(&state, seed.workspace.id, seed.org.id, "missing").await?;
        let pool = (*state.db_pool).clone();
        let app = channels_app(state);
        let bogus = Uuid::now_v7();

        let (status, body) = authed_json(
            app,
            "POST",
            format!("/channels/{channel}/messages"),
            &seed.token,
            Some(json!({ "content": "orphan", "thread_id": bogus })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "expected 422 for missing parent, got {status} {body}"
        );

        let persisted: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM messages WHERE channel_id = $1 AND thread_id = $2::uuid",
        )
        .bind(channel)
        .bind(bogus.to_string())
        .fetch_one(&pool)
        .await?;
        anyhow::ensure!(persisted == 0, "reply to missing parent persisted");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 145)"]
    async fn db_reply_thread_id_rejects_deleted_parent() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let channel = insert_channel(&state, seed.workspace.id, seed.org.id, "deleted").await?;
        let pool = (*state.db_pool).clone();
        let app = channels_app(state);

        let (status, root) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel}/messages"),
            &seed.token,
            Some(json!({ "content": "root to delete" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "root: {status} {root}");
        let root_id = root["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing id: {root}"))?;

        let _ = sqlx::query("UPDATE messages SET is_deleted = TRUE WHERE id = $1::uuid")
            .bind(root_id)
            .execute(&pool)
            .await?;

        let (status, _body) = authed_json(
            app,
            "POST",
            format!("/channels/{channel}/messages"),
            &seed.token,
            Some(json!({ "content": "reply to deleted", "thread_id": root_id })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "expected 422 for deleted parent, got {status}"
        );

        let persisted: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM messages WHERE channel_id = $1 AND thread_id = $2::uuid",
        )
        .bind(channel)
        .bind(root_id)
        .fetch_one(&pool)
        .await?;
        anyhow::ensure!(persisted == 0, "reply to deleted parent persisted");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 181)"]
    #[expect(
        clippy::too_many_lines,
        reason = "one scenario covers Viewer denial, writer flows and admin moderation"
    )]
    async fn db_viewer_cannot_write_channels_or_messages() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let app = channels_app(state.clone());
        let (_viewer, viewer_token) = seed_actor(
            &state,
            &config,
            seed.org.id,
            json!(["channel:read", "message:read"]),
        )
        .await?;
        let (_writer, writer_token) = seed_actor(
            &state,
            &config,
            seed.org.id,
            json!(["channel:write", "message:write", "message:edit"]),
        )
        .await?;
        let (_admin, admin_token) = seed_actor(&state, &config, seed.org.id, json!(["*"])).await?;

        // Viewer cannot create a channel (181); Member/writer can (201 is
        // proven by the seed_member flows elsewhere; here the writer path).
        let (status, body) = authed_json(
            app.clone(),
            "POST",
            "/channels".to_string(),
            &viewer_token,
            Some(json!({ "workspace_id": seed.workspace.id, "name": "intruso" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer create channel must be 403: {status} {body}"
        );

        let (status, created) = authed_json(
            app.clone(),
            "POST",
            "/channels".to_string(),
            &writer_token,
            Some(json!({ "workspace_id": seed.workspace.id, "name": "geral181" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "writer create channel must succeed: {status} {created}"
        );
        let channel_id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing channel id: {created}"))?
            .to_string();

        // Viewer can read (membership) but cannot post.
        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/channels/{channel_id}/messages"),
            &viewer_token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "viewer list: {status} {listed}");

        let (status, body) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &viewer_token,
            Some(json!({ "content": "intrusa" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer post must be 403: {status} {body}"
        );

        // Writer posts; Viewer cannot edit it (not author), writer edits own.
        let (status, msg) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &writer_token,
            Some(json!({ "content": "original" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "post: {status} {msg}");
        let msg_id = msg["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing message id: {msg}"))?
            .to_string();

        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{channel_id}/messages/{msg_id}"),
            &viewer_token,
            Some(json!({ "content": "hackeada" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer edit must be 403: {status} {body}"
        );

        // Non-author Viewer delete: still 403 (authorship remap is internal;
        // the wire body is the generic sanitized forbidden — see error.rs).
        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/channels/{channel_id}/messages/{msg_id}"),
            &viewer_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer delete must be 403: {status} {body}"
        );

        // Author with channel:write (posts via the list) but neither
        // message:edit nor message:write cannot edit own message (181 L2).
        let (_noedit, noedit_token) =
            seed_actor(&state, &config, seed.org.id, json!(["channel:write"])).await?;
        let (status, own) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &noedit_token,
            Some(json!({ "content": "mine" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "noedit post: {status} {own}");
        let own_id = own["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing own message id: {own}"))?
            .to_string();
        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{channel_id}/messages/{own_id}"),
            &noedit_token,
            Some(json!({ "content": "edited without permission" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "author without message:edit/message:write-list must be 403: {status} {body}"
        );

        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{channel_id}/messages/{msg_id}"),
            &writer_token,
            Some(json!({ "content": "editada" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "writer edit: {status} {body}");

        // Author without message:delete cannot delete own message (403);
        // admin moderates (204) — authorship bypass only for the delete list.
        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/channels/{channel_id}/messages/{msg_id}"),
            &writer_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "author without delete perm must be 403: {status} {body}"
        );

        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/channels/{channel_id}/messages/{msg_id}"),
            &admin_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NO_CONTENT,
            "admin moderation delete must succeed: {status} {body}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 185)"]
    #[expect(
        clippy::too_many_lines,
        reason = "one scenario covers rename, validation, viewer/member denials, cross-org and admin cascade"
    )]
    async fn db_channel_rename_and_delete_permissions() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let app = channels_app(state.clone());
        let channel_id = insert_channel(&state, seed.workspace.id, seed.org.id, "geral").await?;

        // A message so preservation after soft-delete can be proven.
        let (status, on_channel) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            Some(json!({ "content": "para cascadear" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "post: {status} {on_channel}");

        // Member (channel:write in fixture) renames.
        let (status, renamed) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{channel_id}"),
            &seed.token,
            Some(json!({ "name": "anuncios" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK && renamed["name"] == "anuncios",
            "member rename must succeed: {status} {renamed}"
        );

        // Empty/oversize names are 422 before any permission question.
        let (status, _) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{channel_id}"),
            &seed.token,
            Some(json!({ "name": "   " })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "blank rename must be 422: {status}"
        );
        let (status, _) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{channel_id}"),
            &seed.token,
            Some(json!({ "name": "x".repeat(256) })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "oversize rename must be 422: {status}"
        );
        // Missing channel -> 404 (same verb, member token).
        let (status, _) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{}", Uuid::now_v7()),
            &seed.token,
            Some(json!({ "name": "fantasma" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "rename missing must be 404: {status}"
        );

        // Viewer cannot rename (403) nor delete (403).
        let (_viewer, viewer_token) = seed_actor(
            &state,
            &config,
            seed.org.id,
            json!(["channel:read", "message:read"]),
        )
        .await?;
        let (status, _) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{channel_id}"),
            &viewer_token,
            Some(json!({ "name": "hackeado" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer rename must be 403: {status}"
        );
        let (status, _) = authed_json(
            app.clone(),
            "DELETE",
            format!("/channels/{channel_id}"),
            &viewer_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer delete must be 403: {status}"
        );

        // Member without channel:delete cannot delete (185) — channel survives.
        let (status, _) = authed_json(
            app.clone(),
            "DELETE",
            format!("/channels/{channel_id}"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "member delete without channel:delete must be 403: {status}"
        );
        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/channels?workspace_id={}", seed.workspace.id),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK
                && listed
                    .as_array()
                    .is_some_and(|arr| arr.iter().any(|c| c["name"] == "anuncios")),
            "channel must survive denied delete: {status} {listed}"
        );

        // Cross-org: another org's member gets ChannelNotAccessible (403).
        let other = seed_member(&state, &config).await?;
        let (status, _) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{channel_id}"),
            &other.token,
            Some(json!({ "name": "invadido" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "cross-org rename: {status}"
        );
        let (status, _) = authed_json(
            app.clone(),
            "DELETE",
            format!("/channels/{channel_id}"),
            &other.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "cross-org delete: {status}"
        );

        // Admin (wildcard) deletes — soft (187): rows survive, reads 404.
        let (_admin, admin_token) = seed_actor(&state, &config, seed.org.id, json!(["*"])).await?;
        let (status, _) = authed_json(
            app.clone(),
            "DELETE",
            format!("/channels/{channel_id}"),
            &admin_token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::NO_CONTENT, "admin delete: {status}");

        // Soft-delete proof (187): the channel row and its messages survive,
        // marked deleted with a timestamp — nothing cascades anymore.
        let (is_deleted, deleted_at_present, msg_count): (bool, bool, i64) = sqlx::query_as(
            "SELECT c.is_deleted, c.deleted_at IS NOT NULL, \
                    (SELECT COUNT(*) FROM messages m WHERE m.channel_id = c.id) \
             FROM channels c WHERE c.id = $1",
        )
        .bind(channel_id)
        .fetch_one(&*state.db_pool)
        .await?;
        anyhow::ensure!(
            is_deleted && deleted_at_present && msg_count == 1,
            "soft delete must preserve channel+messages: deleted={is_deleted} at={deleted_at_present} msgs={msg_count}"
        );

        // Reads treat it as gone: messages 404, list omits it, re-delete 404.
        let (status, _) = authed_json(
            app.clone(),
            "GET",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "deleted channel messages: {status}"
        );
        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/channels?workspace_id={}", seed.workspace.id),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK
                && !listed
                    .as_array()
                    .is_some_and(|arr| arr.iter().any(|c| c["name"] == "anuncios")),
            "deleted channel must be omitted from list: {status} {listed}"
        );
        let (status, _) = authed_json(
            app.clone(),
            "DELETE",
            format!("/channels/{channel_id}"),
            &admin_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "re-delete of soft-deleted must be 404: {status}"
        );

        // Writes to a soft-deleted channel are refused like a missing one
        // (187): post and rename both resolve through the live-only lookup.
        let (status, _) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            Some(json!({ "content": "nao deve gravar" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "post to deleted channel must be 404: {status}"
        );
        let (status, _) = authed_json(
            app.clone(),
            "PATCH",
            format!("/channels/{channel_id}"),
            &seed.token,
            Some(json!({ "name": "zumbi" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "rename of deleted channel must be 404: {status}"
        );

        // Cross-org restore is 404 (org-scoped deleted lookup) and must not
        // resurrect the channel — the member restore below proves it stayed
        // deleted until then.
        let (status, _) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/restore"),
            &other.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "cross-org restore must be 404: {status}"
        );

        // Viewer cannot restore (403); Member (channel:write) can (187).
        let (status, _) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/restore"),
            &viewer_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer restore must be 403: {status}"
        );
        let (status, restored) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/restore"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK && restored["name"] == "anuncios",
            "member restore must succeed: {status} {restored}"
        );

        // Restored: messages readable again, flag cleared, second restore 404.
        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/channels/{channel_id}/messages"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK && listed.as_array().is_some_and(|arr| arr.len() == 1),
            "restored messages must be readable: {status} {listed}"
        );
        let (is_deleted_back, deleted_at_cleared): (bool, bool) =
            sqlx::query_as("SELECT is_deleted, deleted_at IS NULL FROM channels WHERE id = $1")
                .bind(channel_id)
                .fetch_one(&*state.db_pool)
                .await?;
        anyhow::ensure!(
            !is_deleted_back && deleted_at_cleared,
            "restore must clear flag and timestamp"
        );
        let (status, _) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{channel_id}/restore"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "restore of a live channel must be 404: {status}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; run with --ignored --test-threads=1"]
    async fn db_deleted_channels_listing_gated_and_isolated() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let seed = seed_member(&state, &config).await?;
        let app = channels_app(state.clone());
        let uniq = Uuid::now_v7().simple().to_string();
        let older_name = format!("189-antiga-{uniq}");
        let recent_name = format!("189-recente-{uniq}");
        let live_name = format!("189-viva-{uniq}");
        let elsewhere_name = format!("189-outro-ws-{uniq}");
        let older = insert_channel(&state, seed.workspace.id, seed.org.id, &older_name).await?;
        let recent = insert_channel(&state, seed.workspace.id, seed.org.id, &recent_name).await?;
        let _live = insert_channel(&state, seed.workspace.id, seed.org.id, &live_name).await?;
        let other_workspace = PgWorkspaceRepository::new((*state.db_pool).clone())
            .create(Workspace::new(
                seed.org.id,
                &format!("WS2 {uniq}"),
                None,
            ))
            .await?;
        let elsewhere = insert_channel(
            &state,
            other_workspace.id,
            seed.org.id,
            &elsewhere_name,
        )
        .await?;

        let (_admin, admin_token) = seed_actor(&state, &config, seed.org.id, json!(["*"])).await?;
        for id in [older, recent, elsewhere] {
            let (status, _) = authed_json(
                app.clone(),
                "DELETE",
                format!("/channels/{id}"),
                &admin_token,
                None,
            )
            .await?;
            anyhow::ensure!(status == StatusCode::NO_CONTENT, "admin delete {id}: {status}");
        }

        // Member with channel:write lists deleted of this workspace, newest first.
        let (status, deleted) = authed_json(
            app.clone(),
            "GET",
            format!(
                "/channels?workspace_id={}&deleted=true",
                seed.workspace.id
            ),
            &seed.token,
            None,
        )
        .await?;
        let names: Vec<String> = deleted
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|c| c["name"].as_str().map(ToString::to_string))
                    .collect()
            })
            .unwrap_or_default();
        anyhow::ensure!(
            status == StatusCode::OK && names == vec![recent_name.clone(), older_name.clone()],
            "deleted listing must be newest-first and workspace-scoped: {status} {deleted}"
        );
        anyhow::ensure!(
            deleted
                .as_array()
                .is_some_and(|arr| arr.iter().all(|c| c["deleted_at"].is_string())),
            "deleted listing must carry deleted_at timestamps: {deleted}"
        );

        // Live listing remains unchanged (deleted omitted, live present).
        let (status, live_listed) = authed_json(
            app.clone(),
            "GET",
            format!("/channels?workspace_id={}", seed.workspace.id),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK
                && live_listed
                    .as_array()
                    .is_some_and(|arr| arr.iter().any(|c| c["name"] == live_name))
                && !live_listed
                    .as_array()
                    .is_some_and(|arr| arr.iter().any(|c| c["name"] == older_name)),
            "live listing must be unchanged: {status} {live_listed}"
        );

        // Viewer (no channel:write) cannot list deleted channels.
        let (_viewer, viewer_token) = seed_actor(
            &state,
            &config,
            seed.org.id,
            json!(["channel:read", "message:read"]),
        )
        .await?;
        let (status, _) = authed_json(
            app.clone(),
            "GET",
            format!(
                "/channels?workspace_id={}&deleted=true",
                seed.workspace.id
            ),
            &viewer_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer deleted listing must be 403: {status}"
        );

        // Other workspace of the same org lists only its own deleted channel.
        let (status, other_deleted) = authed_json(
            app.clone(),
            "GET",
            format!(
                "/channels?workspace_id={}&deleted=true",
                other_workspace.id
            ),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK
                && other_deleted.as_array().is_some_and(|arr| {
                    arr.len() == 1 && arr[0]["name"] == elsewhere_name
                }),
            "deleted listing must stay inside its workspace: {status} {other_deleted}"
        );

        // Cross-org member cannot list this workspace's deleted channels.
        let other = seed_member(&state, &config).await?;
        let (status, _) = authed_json(
            app.clone(),
            "GET",
            format!(
                "/channels?workspace_id={}&deleted=true",
                seed.workspace.id
            ),
            &other.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "cross-org deleted listing must be 403: {status}"
        );

        // Restore still works through the 187 endpoint; deleted list shrinks.
        let (status, _) = authed_json(
            app.clone(),
            "POST",
            format!("/channels/{older}/restore"),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "member restore: {status}");
        let (status, after) = authed_json(
            app.clone(),
            "GET",
            format!(
                "/channels?workspace_id={}&deleted=true",
                seed.workspace.id
            ),
            &seed.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK
                && after
                    .as_array()
                    .is_some_and(|arr| arr.len() == 1 && arr[0]["name"] == recent_name),
            "restored channel must leave the deleted listing: {status} {after}"
        );
        Ok(())
    }
}
