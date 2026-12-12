//! Contract tests for direct-message endpoints.

#[cfg(test)]
mod db_dms {
    use axum::{
        Router,
        body::Body,
        http::{HeaderMap, Request, StatusCode},
    };
    use chrono::{Duration, Utc};
    use flora_api::{
        routes::dms::create_dms_router,
        state::{AppState, oidc_transactions::OidcTransactionStore},
    };
    use flora_core::{
        config::Config,
        models::{Membership, Organization, Role, Session, User},
        repositories::{
            PgFileRepository, PgMembershipRepository, PgMessageRepository,
            PgNotificationRepository, PgOrganizationRepository, PgRoleRepository,
            PgSessionRepository, PgTaskRepository, PgUserRepository, PgWorkspaceRepository,
        },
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
        let mut config = Config::default();
        // Config::default() reads STORAGE_LOCAL_PATH (absent in CI); use a
        // writable per-run temp root so attachment contracts never depend on
        // /var/flora/storage existing on the runner.
        config.storage.local_path = std::env::temp_dir()
            .join(format!("flora-dm-contracts-{}", Uuid::now_v7()))
            .to_string_lossy()
            .into_owned();
        let state = make_test_state(pool, &config);
        Ok(Some((state, config)))
    }

    struct Seed {
        user: User,
        token: String,
    }

    async fn seed_org(state: &AppState, uniq: &str) -> anyhow::Result<(Organization, Role)> {
        let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let org = org_repo
            .create(Organization::new(
                &format!("DmOrg {uniq}"),
                &format!("dmorg-{uniq}"),
            ))
            .await?;
        let mut role = Role::new(org.id, "Member");
        // 184: production Member write set (message/file) so DM mutations
        // pass the permission guards; reads stay participant-gated.
        role.permissions = serde_json::json!([
            "message:read",
            "message:write",
            "message:edit",
            "file:read",
            "file:write"
        ]);
        let role = role_repo.create(role).await?;
        Ok((org, role))
    }

    async fn seed_member(
        state: &AppState,
        config: &Config,
        org: &Organization,
        role: &Role,
        label: &str,
    ) -> anyhow::Result<Seed> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());

        let user = user_repo
            .create(User::new(
                &format!("dm-{label}-{uniq}@example.test"),
                &format!("DM {label} User"),
            ))
            .await?;
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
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

        Ok(Seed { user, token })
    }

    fn dms_app(state: AppState) -> Router {
        Router::new()
            .nest("/dms", create_dms_router())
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

    fn conversation_id(body: &Value) -> anyhow::Result<String> {
        body["id"]
            .as_str()
            .map(ToString::to_string)
            .ok_or_else(|| anyhow::anyhow!("missing conversation id: {body}"))
    }

    fn listed_conversations(body: &Value) -> anyhow::Result<&[Value]> {
        body["conversations"]
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| anyhow::anyhow!("missing conversations array: {body}"))
    }

    fn contains_conversation(body: &Value, conversation_id: &str) -> anyhow::Result<bool> {
        Ok(listed_conversations(body)?
            .iter()
            .any(|conversation| conversation["id"].as_str() == Some(conversation_id)))
    }

    fn listed_messages(body: &Value) -> anyhow::Result<&[Value]> {
        body["messages"]
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| anyhow::anyhow!("missing messages array: {body}"))
    }

    async fn listed_unread(app: Router, token: &str, conversation_id: &str) -> anyhow::Result<i64> {
        let (status, listed) = authed_json(app, "GET", "/dms".to_string(), token, None).await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        let conversation = listed_conversations(&listed)?
            .iter()
            .find(|conversation| conversation["id"].as_str() == Some(conversation_id))
            .ok_or_else(|| {
                anyhow::anyhow!("conversation {conversation_id} not listed: {listed}")
            })?;
        conversation["unread_count"]
            .as_i64()
            .ok_or_else(|| anyhow::anyhow!("missing unread_count: {conversation}"))
    }

    async fn total_unread(app: Router, token: &str) -> anyhow::Result<i64> {
        let (status, body) =
            authed_json(app, "GET", "/dms/unread-count".to_string(), token, None).await?;
        anyhow::ensure!(status == StatusCode::OK, "unread-count: {status} {body}");
        body["unread_count"]
            .as_i64()
            .ok_or_else(|| anyhow::anyhow!("missing unread_count: {body}"))
    }

    async fn read_marks(
        state: &AppState,
        conversation_id: &str,
    ) -> anyhow::Result<(Option<chrono::DateTime<Utc>>, Option<chrono::DateTime<Utc>>)> {
        let row =
            sqlx::query_as::<_, (Option<chrono::DateTime<Utc>>, Option<chrono::DateTime<Utc>>)>(
                "SELECT participant_a_last_read_at, participant_b_last_read_at
             FROM dm_conversations
             WHERE id = $1",
            )
            .bind(Uuid::parse_str(conversation_id)?)
            .fetch_one(&*state.db_pool)
            .await?;
        Ok(row)
    }

    async fn create_dm(
        app: Router,
        token: &str,
        peer_id: Uuid,
    ) -> anyhow::Result<(StatusCode, Value)> {
        authed_json(
            app,
            "POST",
            "/dms".to_string(),
            token,
            Some(json!({ "user_id": peer_id })),
        )
        .await
    }

    async fn send_message(
        app: Router,
        token: &str,
        conversation_id: &str,
        content: &str,
    ) -> anyhow::Result<Value> {
        let (status, message) = authed_json(
            app,
            "POST",
            format!("/dms/{conversation_id}/messages"),
            token,
            Some(json!({ "content": content })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "send: {status} {message}");
        Ok(message)
    }

    fn message_id(body: &Value) -> anyhow::Result<String> {
        body["id"]
            .as_str()
            .map(ToString::to_string)
            .ok_or_else(|| anyhow::anyhow!("missing message id: {body}"))
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 146)"]
    async fn db_dm_create_is_idempotent() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, first) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "first create: {status} {first}");
        let first_id = conversation_id(&first)?;

        let (status, second) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "second create: {status} {second}");
        anyhow::ensure!(
            conversation_id(&second)? == first_id,
            "expected the same conversation id: {} != {first_id}",
            conversation_id(&second)?
        );

        let (status, listed) =
            authed_json(app.clone(), "GET", "/dms".to_string(), &alice.token, None).await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        let conversations = listed_conversations(&listed)?;
        anyhow::ensure!(
            conversations.len() == 1,
            "expected exactly one conversation: {listed}"
        );
        anyhow::ensure!(
            contains_conversation(&listed, &first_id)?,
            "conversation not listed: {listed}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 146)"]
    async fn db_dm_list_is_participant_scoped() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let carol = seed_member(&state, &config, &org, &role, "carol").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        let (status, listed) =
            authed_json(app.clone(), "GET", "/dms".to_string(), &alice.token, None).await?;
        anyhow::ensure!(status == StatusCode::OK, "alice list: {status} {listed}");
        anyhow::ensure!(
            contains_conversation(&listed, &conversation_id)?,
            "alice should see the conversation: {listed}"
        );

        let (status, listed) =
            authed_json(app.clone(), "GET", "/dms".to_string(), &bob.token, None).await?;
        anyhow::ensure!(status == StatusCode::OK, "bob list: {status} {listed}");
        anyhow::ensure!(
            contains_conversation(&listed, &conversation_id)?,
            "bob should see the conversation: {listed}"
        );

        let (status, listed) =
            authed_json(app.clone(), "GET", "/dms".to_string(), &carol.token, None).await?;
        anyhow::ensure!(status == StatusCode::OK, "carol list: {status} {listed}");
        anyhow::ensure!(
            !contains_conversation(&listed, &conversation_id)?,
            "carol must not see the conversation: {listed}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 146)"]
    async fn db_dm_message_send_and_list() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let alice_id = alice.user.id.to_string();

        for content in ["primeira mensagem", "segunda mensagem"] {
            let (status, message) = authed_json(
                app.clone(),
                "POST",
                format!("/dms/{conversation_id}/messages"),
                &alice.token,
                Some(json!({ "content": content })),
            )
            .await?;
            anyhow::ensure!(status == StatusCode::CREATED, "send: {status} {message}");
            anyhow::ensure!(
                message["content"].as_str() == Some(content),
                "unexpected message body: {message}"
            );
            anyhow::ensure!(
                message["sender_id"].as_str() == Some(alice_id.as_str()),
                "unexpected sender: {message}"
            );
        }

        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list messages: {status} {listed}");
        let messages = listed_messages(&listed)?;
        anyhow::ensure!(messages.len() == 2, "expected two messages: {listed}");
        anyhow::ensure!(
            messages[0]["content"].as_str() == Some("primeira mensagem")
                && messages[1]["content"].as_str() == Some("segunda mensagem"),
            "expected ascending order: {listed}"
        );
        let first_message_id = message_id(&messages[0])?;

        let (status, after) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages?after={first_message_id}"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "after list: {status} {after}");
        let after_messages = listed_messages(&after)?;
        anyhow::ensure!(
            after_messages.len() == 1
                && after_messages[0]["content"].as_str() == Some("segunda mensagem"),
            "expected only the message after the cursor: {after}"
        );

        let (status, invalid) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages?after=not-a-uuid"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "invalid after cursor must be 422: {status} {invalid}"
        );

        Ok(())
    }

    async fn list_dm_messages_page(
        app: Router,
        token: &str,
        uri: String,
    ) -> anyhow::Result<(StatusCode, Value)> {
        authed_json(app, "GET", uri, token, None).await
    }

    async fn dm_page_contents(
        app: Router,
        token: &str,
        uri: String,
    ) -> anyhow::Result<Vec<String>> {
        let (status, body) = list_dm_messages_page(app, token, uri).await?;
        anyhow::ensure!(status == StatusCode::OK, "list messages: {status} {body}");
        let mut contents = Vec::new();
        for message in listed_messages(&body)? {
            let content = message["content"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("missing content: {body}"))?;
            contents.push(content.to_string());
        }
        Ok(contents)
    }

    async fn seed_five_dm_messages(
        app: Router,
        token: &str,
        conversation_id: &str,
    ) -> anyhow::Result<Vec<String>> {
        for index in 1..=5 {
            let content = format!("mensagem {index}");
            let (status, message) = authed_json(
                app.clone(),
                "POST",
                format!("/dms/{conversation_id}/messages"),
                token,
                Some(json!({ "content": content })),
            )
            .await?;
            anyhow::ensure!(status == StatusCode::CREATED, "send: {status} {message}");
        }
        let (status, listed) =
            list_dm_messages_page(app, token, format!("/dms/{conversation_id}/messages")).await?;
        anyhow::ensure!(status == StatusCode::OK, "list messages: {status} {listed}");
        let all = listed_messages(&listed)?;
        anyhow::ensure!(all.len() == 5, "expected five messages: {listed}");
        let mut ids = Vec::new();
        for message in all {
            ids.push(message_id(message)?);
        }
        Ok(ids)
    }

    async fn assert_dm_before_422(app: Router, token: &str, uri: String) -> anyhow::Result<()> {
        let (status, body) = list_dm_messages_page(app, token, uri).await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "expected 422: {status} {body}"
        );
        anyhow::ensure!(
            body["field"].as_str() == Some("before"),
            "expected field=before: {body}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (spec 208)"]
    async fn db_dm_before_pagination_walks_backwards() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let carol = seed_member(&state, &config, &org, &role, "carol").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let ids = seed_five_dm_messages(app.clone(), &alice.token, &conversation_id).await?;
        let base = format!("/dms/{conversation_id}/messages");

        // Backward page of 2 before the third message: the first two, ascending.
        let contents = dm_page_contents(
            app.clone(),
            &bob.token,
            format!("{base}?before={}&limit=2", ids[2]),
        )
        .await?;
        let got: Vec<&str> = contents.iter().map(String::as_str).collect();
        anyhow::ensure!(
            got == ["mensagem 1", "mensagem 2"],
            "expected the two messages before the cursor: {contents:?}"
        );

        // Before the last message with room for 2: messages 3 and 4.
        let contents = dm_page_contents(
            app.clone(),
            &bob.token,
            format!("{base}?before={}&limit=2", ids[4]),
        )
        .await?;
        let got: Vec<&str> = contents.iter().map(String::as_str).collect();
        anyhow::ensure!(
            got == ["mensagem 3", "mensagem 4"],
            "expected messages 3-4 before the last cursor: {contents:?}"
        );

        // Before the first message: exhausted, empty page (not an error).
        let contents =
            dm_page_contents(app.clone(), &bob.token, format!("{base}?before={}", ids[0])).await?;
        anyhow::ensure!(contents.is_empty(), "expected empty page: {contents:?}");

        // Invalid cursor must be a 422 naming the field.
        assert_dm_before_422(app.clone(), &bob.token, format!("{base}?before=not-a-uuid")).await?;

        // Both cursors together are rejected before touching the conversation.
        assert_dm_before_422(
            app.clone(),
            &bob.token,
            format!("{base}?before={}&after={}", ids[2], ids[0]),
        )
        .await?;

        // Non-participant cannot walk the conversation backwards either.
        let (status, forbidden) = list_dm_messages_page(
            app.clone(),
            &carol.token,
            format!("{base}?before={}", ids[2]),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-participant before list must be 403: {status} {forbidden}"
        );

        // A member of another organization cannot walk it backwards either:
        // the conversation is invisible outside its tenant scope.
        let (other_org, other_role) =
            seed_org(&state, &format!("other-{}", Uuid::now_v7().simple())).await?;
        let outsider = seed_member(&state, &config, &other_org, &other_role, "outsider").await?;
        let (status, forbidden) = list_dm_messages_page(
            app.clone(),
            &outsider.token,
            format!("{base}?before={}", ids[2]),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "cross-org before list must be 403: {status} {forbidden}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 146)"]
    async fn db_dm_rejects_self_and_non_member() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let uniq = Uuid::now_v7().simple().to_string();
        let (org, role) = seed_org(&state, &uniq).await?;
        let (other_org, other_role) = seed_org(&state, &format!("other-{uniq}")).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let outsider = seed_member(&state, &config, &other_org, &other_role, "outsider").await?;
        let app = dms_app(state.clone());

        let (status, body) = create_dm(app.clone(), &alice.token, alice.user.id).await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "self conversation must be rejected: {status} {body}"
        );

        let (status, body) = create_dm(app.clone(), &alice.token, outsider.user.id).await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "cross-org conversation must be rejected: {status} {body}"
        );

        let (status, listed) =
            authed_json(app.clone(), "GET", "/dms".to_string(), &alice.token, None).await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        anyhow::ensure!(
            listed_conversations(&listed)?.is_empty(),
            "rejected creations must not persist: {listed}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 146)"]
    async fn db_dm_non_participant_forbidden() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let carol = seed_member(&state, &config, &org, &role, "carol").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        let (status, body) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &carol.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-participant list must be forbidden: {status} {body}"
        );

        let (status, body) = authed_json(
            app.clone(),
            "POST",
            format!("/dms/{conversation_id}/messages"),
            &carol.token,
            Some(json!({ "content": "intrusion" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-participant send must be forbidden: {status} {body}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 160)"]
    async fn db_dm_presence_reports_online_peer_and_forbids_non_participant() -> anyhow::Result<()>
    {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let carol = seed_member(&state, &config, &org, &role, "carol").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        let (status, body) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/presence"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "presence: {status} {body}");
        anyhow::ensure!(
            body["user_id"] == bob.user.id.to_string(),
            "peer id: {body}"
        );
        anyhow::ensure!(body["online"] == false, "offline before connect: {body}");

        let _ = state.presence.enter(bob.user.id);
        let (status, body) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/presence"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "presence online: {status} {body}");
        anyhow::ensure!(body["online"] == true, "online after enter: {body}");

        let (status, body) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/presence"),
            &carol.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-participant presence must be forbidden: {status} {body}"
        );

        let _ = state.presence.leave(bob.user.id);
        let (status, body) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/presence"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "presence offline: {status} {body}"
        );
        anyhow::ensure!(body["online"] == false, "offline after leave: {body}");

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 146)"]
    async fn db_dm_rejects_oversized_content() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        let oversized = "x".repeat(10_001);
        let (status, body) = authed_json(
            app.clone(),
            "POST",
            format!("/dms/{conversation_id}/messages"),
            &alice.token,
            Some(json!({ "content": oversized })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "oversized content must be rejected: {status} {body}"
        );

        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM dm_messages WHERE conversation_id = $1")
                .bind(Uuid::parse_str(&conversation_id)?)
                .fetch_one(&*state.db_pool)
                .await?;
        anyhow::ensure!(
            count == 0,
            "rejected message must not persist: {count} rows"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 150)"]
    #[expect(
        clippy::too_many_lines,
        reason = "one scenario covers edit, 10k boundary, invalid input and listing"
    )]
    async fn db_dm_edit_message_by_author() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let message = send_message(app.clone(), &alice.token, &conversation_id, "original").await?;
        let message_id = message_id(&message)?;
        let alice_id = alice.user.id.to_string();

        let (status, edited) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &alice.token,
            Some(json!({ "content": "  editada  " })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "edit: {status} {edited}");
        anyhow::ensure!(
            edited["content"].as_str() == Some("editada"),
            "expected trimmed content: {edited}"
        );
        anyhow::ensure!(
            edited["sender_id"].as_str() == Some(alice_id.as_str()),
            "unexpected sender: {edited}"
        );
        let created_at = chrono::DateTime::parse_from_rfc3339(
            edited["created_at"].as_str().unwrap_or_default(),
        )?;
        let updated_at = chrono::DateTime::parse_from_rfc3339(
            edited["updated_at"].as_str().unwrap_or_default(),
        )?;
        anyhow::ensure!(
            updated_at > created_at,
            "updated_at must advance: {updated_at} <= {created_at}"
        );

        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        let messages = listed_messages(&listed)?;
        anyhow::ensure!(
            messages.len() == 1 && messages[0]["content"].as_str() == Some("editada"),
            "edit must be visible to the peer: {listed}"
        );

        let boundary = "a".repeat(10_000);
        let (status, edited) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &alice.token,
            Some(json!({ "content": boundary })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "10000-char edit must succeed: {status} {edited}"
        );
        anyhow::ensure!(
            edited["content"].as_str().map(str::len) == Some(10_000),
            "10000-char content must be preserved: {}",
            edited["content"].as_str().map_or(0, str::len)
        );

        let (status, restored) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &alice.token,
            Some(json!({ "content": "editada" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "restore: {status} {restored}");

        for invalid in [String::new(), "   ".to_string(), "x".repeat(10_001)] {
            let (status, body) = authed_json(
                app.clone(),
                "PATCH",
                format!("/dms/{conversation_id}/messages/{message_id}"),
                &alice.token,
                Some(json!({ "content": invalid })),
            )
            .await?;
            anyhow::ensure!(
                status == StatusCode::UNPROCESSABLE_ENTITY,
                "invalid content must be rejected: {status} {body}"
            );
        }

        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "list after invalid: {status} {listed}"
        );
        anyhow::ensure!(
            listed_messages(&listed)?[0]["content"].as_str() == Some("editada"),
            "rejected edits must not mutate content: {listed}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 150)"]
    async fn db_dm_edit_forbidden_for_non_author() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let message = send_message(app.clone(), &alice.token, &conversation_id, "original").await?;
        let message_id = message_id(&message)?;

        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &bob.token,
            Some(json!({ "content": "hijacked" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-author edit must be forbidden: {status} {body}"
        );

        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-author delete must be forbidden: {status} {body}"
        );

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM dm_messages WHERE id = $1")
            .bind(Uuid::parse_str(&message_id)?)
            .fetch_one(&*state.db_pool)
            .await?;
        anyhow::ensure!(
            count == 1,
            "message must survive forbidden edit/delete: {count} rows"
        );

        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        anyhow::ensure!(
            listed_messages(&listed)?[0]["content"].as_str() == Some("original"),
            "forbidden edit must not mutate content: {listed}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 150)"]
    async fn db_dm_edit_delete_reject_message_from_other_conversation() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let carol = seed_member(&state, &config, &org, &role, "carol").await?;
        let app = dms_app(state.clone());

        let (status, with_bob) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create bob: {status} {with_bob}");
        let bob_conversation = conversation_id(&with_bob)?;
        let message =
            send_message(app.clone(), &alice.token, &bob_conversation, "original").await?;
        let message_id = message_id(&message)?;

        let (status, with_carol) = create_dm(app.clone(), &alice.token, carol.user.id).await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "create carol: {status} {with_carol}"
        );
        let carol_conversation = conversation_id(&with_carol)?;

        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{carol_conversation}/messages/{message_id}"),
            &alice.token,
            Some(json!({ "content": "moved" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "cross-conversation edit must be not found: {status} {body}"
        );

        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/dms/{carol_conversation}/messages/{message_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "cross-conversation delete must be not found: {status} {body}"
        );

        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{bob_conversation}/messages"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        anyhow::ensure!(
            listed_messages(&listed)?[0]["content"].as_str() == Some("original"),
            "cross-conversation operations must not mutate: {listed}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 150)"]
    async fn db_dm_delete_message_by_author() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        // 184: deleting requires message:delete (or admin) — the production
        // Member lacks it, so the author uses a deleter-capable role here.
        let alice = seed_actor(
            &state,
            &config,
            &org,
            "alice",
            serde_json::json!(["message:write", "message:delete"]),
        )
        .await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let message = send_message(app.clone(), &alice.token, &conversation_id, "apagar").await?;
        let message_id = message_id(&message)?;

        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::NO_CONTENT, "delete: {status} {body}");

        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        anyhow::ensure!(
            listed_messages(&listed)?.is_empty(),
            "deleted message must disappear: {listed}"
        );

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM dm_messages WHERE id = $1")
            .bind(Uuid::parse_str(&message_id)?)
            .fetch_one(&*state.db_pool)
            .await?;
        anyhow::ensure!(count == 0, "delete must be hard: {count} rows");

        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "repeated delete must be not found: {status} {body}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 150)"]
    async fn db_dm_delete_forbidden_for_non_participant() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let carol = seed_member(&state, &config, &org, &role, "carol").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let message =
            send_message(app.clone(), &alice.token, &conversation_id, "protegida").await?;
        let message_id = message_id(&message)?;

        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &carol.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-participant delete must be forbidden: {status} {body}"
        );

        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &carol.token,
            Some(json!({ "content": "hijacked" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-participant edit must be forbidden: {status} {body}"
        );

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM dm_messages WHERE id = $1")
            .bind(Uuid::parse_str(&message_id)?)
            .fetch_one(&*state.db_pool)
            .await?;
        anyhow::ensure!(
            count == 1,
            "message must survive forbidden delete/edit: {count} rows"
        );

        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        anyhow::ensure!(
            listed_messages(&listed)?[0]["content"].as_str() == Some("protegida"),
            "forbidden delete must not remove: {listed}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 151)"]
    async fn db_dm_unread_counts_peer_messages_only() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        let _ = send_message(app.clone(), &alice.token, &conversation_id, "primeira").await?;
        let _ = send_message(app.clone(), &alice.token, &conversation_id, "segunda").await?;

        anyhow::ensure!(
            listed_unread(app.clone(), &bob.token, &conversation_id).await? == 2,
            "bob must see both peer messages as unread"
        );
        anyhow::ensure!(
            listed_unread(app.clone(), &alice.token, &conversation_id).await? == 0,
            "alice's own messages must not count as unread"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 151)"]
    async fn db_dm_unread_null_last_read_counts_all_peer_messages() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        anyhow::ensure!(
            listed_unread(app.clone(), &alice.token, &conversation_id).await? == 0,
            "an empty conversation must report zero unread"
        );
        anyhow::ensure!(
            listed_unread(app.clone(), &bob.token, &conversation_id).await? == 0,
            "an empty conversation must report zero unread for bob"
        );

        for content in ["um", "dois", "três"] {
            let _ = send_message(app.clone(), &bob.token, &conversation_id, content).await?;
        }

        anyhow::ensure!(
            listed_unread(app.clone(), &alice.token, &conversation_id).await? == 3,
            "a NULL last-read must count all peer messages"
        );
        anyhow::ensure!(
            listed_unread(app.clone(), &bob.token, &conversation_id).await? == 0,
            "bob's own messages must not count as unread"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 151)"]
    async fn db_dm_read_marks_actor_only_and_is_idempotent() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        let _ = send_message(app.clone(), &alice.token, &conversation_id, "a1").await?;
        let _ = send_message(app.clone(), &alice.token, &conversation_id, "a2").await?;
        let _ = send_message(app.clone(), &bob.token, &conversation_id, "b1").await?;

        anyhow::ensure!(
            listed_unread(app.clone(), &bob.token, &conversation_id).await? == 2,
            "bob starts with two unread peer messages"
        );
        anyhow::ensure!(
            listed_unread(app.clone(), &alice.token, &conversation_id).await? == 1,
            "alice starts with one unread peer message"
        );

        for _ in 0..2 {
            let (status, body) = authed_json(
                app.clone(),
                "POST",
                format!("/dms/{conversation_id}/read"),
                &bob.token,
                None,
            )
            .await?;
            anyhow::ensure!(status == StatusCode::NO_CONTENT, "read: {status} {body}");
            anyhow::ensure!(
                listed_unread(app.clone(), &bob.token, &conversation_id).await? == 0,
                "bob's unread count must be zero after reading"
            );
            anyhow::ensure!(
                listed_unread(app.clone(), &alice.token, &conversation_id).await? == 1,
                "bob's read must not clear alice's unread count"
            );
        }

        let (alice_mark, bob_mark) = read_marks(&state, &conversation_id).await?;
        anyhow::ensure!(bob_mark.is_some(), "bob's read timestamp must be recorded");
        anyhow::ensure!(
            alice_mark.is_none(),
            "bob's read must not touch alice's read timestamp"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 151)"]
    async fn db_dm_unread_after_read_counts_only_new_peer_messages() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        let _ = send_message(app.clone(), &alice.token, &conversation_id, "antes 1").await?;
        let _ = send_message(app.clone(), &alice.token, &conversation_id, "antes 2").await?;

        let (status, body) = authed_json(
            app.clone(),
            "POST",
            format!("/dms/{conversation_id}/read"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::NO_CONTENT, "read: {status} {body}");
        anyhow::ensure!(
            listed_unread(app.clone(), &bob.token, &conversation_id).await? == 0,
            "reading must clear the existing unread count"
        );

        let _ = send_message(app.clone(), &alice.token, &conversation_id, "depois").await?;

        anyhow::ensure!(
            listed_unread(app.clone(), &bob.token, &conversation_id).await? == 1,
            "only the message after the read mark must count"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 151)"]
    async fn db_dm_read_forbidden_for_non_participant() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let carol = seed_member(&state, &config, &org, &role, "carol").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let _ = send_message(app.clone(), &alice.token, &conversation_id, "privada").await?;

        let (status, body) = authed_json(
            app.clone(),
            "POST",
            format!("/dms/{conversation_id}/read"),
            &carol.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-participant read must be forbidden: {status} {body}"
        );

        let (alice_mark, bob_mark) = read_marks(&state, &conversation_id).await?;
        anyhow::ensure!(
            alice_mark.is_none() && bob_mark.is_none(),
            "forbidden read must not mutate read timestamps"
        );
        anyhow::ensure!(
            listed_unread(app.clone(), &bob.token, &conversation_id).await? == 1,
            "bob's unread count must survive carol's forbidden read"
        );
        anyhow::ensure!(
            listed_unread(app.clone(), &alice.token, &conversation_id).await? == 0,
            "alice's unread count must survive carol's forbidden read"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 151)"]
    async fn db_dm_read_not_found_cross_org_or_unknown() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let uniq = Uuid::now_v7().simple().to_string();
        let (org, role) = seed_org(&state, &format!("acme-{uniq}")).await?;
        let (other_org, other_role) = seed_org(&state, &format!("other-{uniq}")).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let dave = seed_member(&state, &config, &other_org, &other_role, "dave").await?;
        let erin = seed_member(&state, &config, &other_org, &other_role, "erin").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create own: {status} {created}");
        let own_conversation = conversation_id(&created)?;

        let (status, foreign) = create_dm(app.clone(), &dave.token, erin.user.id).await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "create foreign: {status} {foreign}"
        );
        let foreign_conversation = conversation_id(&foreign)?;
        let _ = send_message(app.clone(), &dave.token, &foreign_conversation, "outra org").await?;

        let (status, body) = authed_json(
            app.clone(),
            "POST",
            format!("/dms/{foreign_conversation}/read"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "cross-org read must be not found: {status} {body}"
        );

        let unknown = Uuid::now_v7();
        let (status, body) = authed_json(
            app.clone(),
            "POST",
            format!("/dms/{unknown}/read"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "unknown conversation read must be not found: {status} {body}"
        );

        let (dave_mark, erin_mark) = read_marks(&state, &foreign_conversation).await?;
        anyhow::ensure!(
            dave_mark.is_none() && erin_mark.is_none(),
            "cross-org read must not mutate the foreign conversation"
        );
        let (alice_mark, bob_mark) = read_marks(&state, &own_conversation).await?;
        anyhow::ensure!(
            alice_mark.is_none() && bob_mark.is_none(),
            "not-found reads must not mutate the actor's conversation"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 152)"]
    async fn db_dm_total_unread_counts_peer_messages_only() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let carol = seed_member(&state, &config, &org, &role, "carol").await?;
        let diana = seed_member(&state, &config, &org, &role, "diana").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "create alice/bob: {status} {created}"
        );
        let alice_bob = conversation_id(&created)?;
        let _ = send_message(app.clone(), &alice.token, &alice_bob, "a1").await?;
        let _ = send_message(app.clone(), &alice.token, &alice_bob, "a2").await?;
        let _ = send_message(app.clone(), &bob.token, &alice_bob, "b1").await?;

        let (status, created) = create_dm(app.clone(), &bob.token, carol.user.id).await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "create bob/carol: {status} {created}"
        );
        let bob_carol = conversation_id(&created)?;
        for content in ["c1", "c2", "c3"] {
            let _ = send_message(app.clone(), &carol.token, &bob_carol, content).await?;
        }
        let _ = send_message(app.clone(), &bob.token, &bob_carol, "b2").await?;

        let (status, created) = create_dm(app.clone(), &bob.token, diana.user.id).await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "create bob/diana: {status} {created}"
        );

        anyhow::ensure!(
            total_unread(app.clone(), &bob.token).await? == 5,
            "bob must total peer messages across conversations"
        );
        anyhow::ensure!(
            total_unread(app.clone(), &alice.token).await? == 1,
            "alice must only count bob's message"
        );
        anyhow::ensure!(
            total_unread(app.clone(), &diana.token).await? == 0,
            "an empty conversation must contribute zero"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 152)"]
    async fn db_dm_total_unread_after_read_is_zero() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        let _ = send_message(app.clone(), &alice.token, &conversation_id, "a1").await?;
        let _ = send_message(app.clone(), &alice.token, &conversation_id, "a2").await?;

        anyhow::ensure!(
            total_unread(app.clone(), &bob.token).await? == 2,
            "bob must see alice's two messages"
        );
        anyhow::ensure!(
            total_unread(app.clone(), &alice.token).await? == 0,
            "alice's own messages must not count"
        );

        let _ = send_message(app.clone(), &bob.token, &conversation_id, "b1").await?;

        anyhow::ensure!(
            total_unread(app.clone(), &alice.token).await? == 1,
            "alice must see bob's new message"
        );
        anyhow::ensure!(
            total_unread(app.clone(), &bob.token).await? == 2,
            "bob's own message must not change his total"
        );

        for _ in 0..2 {
            let (status, body) = authed_json(
                app.clone(),
                "POST",
                format!("/dms/{conversation_id}/read"),
                &bob.token,
                None,
            )
            .await?;
            anyhow::ensure!(status == StatusCode::NO_CONTENT, "read: {status} {body}");
            anyhow::ensure!(
                total_unread(app.clone(), &bob.token).await? == 0,
                "bob's total must be zero after reading"
            );
        }

        anyhow::ensure!(
            total_unread(app.clone(), &alice.token).await? == 1,
            "bob's read must not clear alice's total"
        );

        Ok(())
    }
    fn multipart_body(filename: &str, mime: &str, bytes: &[u8]) -> (String, Vec<u8>) {
        let boundary = format!("----flora{}", Uuid::now_v7());
        let mut body = Vec::new();
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {mime}\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        (boundary, body)
    }

    async fn upload_attachment(
        app: Router,
        token: &str,
        conversation_id: &str,
        message_id: &str,
        bytes: &[u8],
    ) -> anyhow::Result<(StatusCode, Value)> {
        let (boundary, body) = multipart_body("nota.txt", "text/plain", bytes);
        let req = Request::builder()
            .method("POST")
            .uri(format!(
                "/dms/{conversation_id}/messages/{message_id}/attachment"
            ))
            .header("authorization", format!("Bearer {token}"))
            .header(
                "content-type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))?;
        let resp = ServiceExt::oneshot(app, req).await?;
        let status = resp.status();
        let json = json_body(resp).await.unwrap_or(Value::Null);
        Ok((status, json))
    }

    async fn download_attachment(
        app: Router,
        token: &str,
        conversation_id: &str,
        message_id: &str,
    ) -> anyhow::Result<(StatusCode, HeaderMap, Vec<u8>)> {
        let req = Request::builder()
            .method("GET")
            .uri(format!(
                "/dms/{conversation_id}/messages/{message_id}/attachment"
            ))
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())?;
        let resp = ServiceExt::oneshot(app, req).await?;
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await?
            .to_vec();
        Ok((status, headers, bytes))
    }

    async fn attachment_path(state: &AppState, message_id: &str) -> anyhow::Result<String> {
        let path: Option<String> =
            sqlx::query_scalar("SELECT attachment_path FROM dm_messages WHERE id = $1")
                .bind(Uuid::parse_str(message_id)?)
                .fetch_one(&*state.db_pool)
                .await?;
        path.ok_or_else(|| anyhow::anyhow!("message {message_id} has no attachment_path"))
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 169)"]
    async fn db_dm_attachment_upload_list_download_and_authorization() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let carol = seed_member(&state, &config, &org, &role, "carol").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let message =
            send_message(app.clone(), &alice.token, &conversation_id, "com anexo").await?;
        let message_id = message_id(&message)?;
        let content = b"anexo de teste\n";

        let (status, uploaded) = upload_attachment(
            app.clone(),
            &alice.token,
            &conversation_id,
            &message_id,
            content,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "upload: {status} {uploaded}");
        anyhow::ensure!(
            uploaded["attachment_name"].as_str() == Some("nota.txt"),
            "attachment name: {uploaded}"
        );
        anyhow::ensure!(
            uploaded["attachment_mime"].as_str() == Some("text/plain"),
            "attachment mime: {uploaded}"
        );
        anyhow::ensure!(
            uploaded["attachment_size_bytes"].as_i64()
                == Some(i64::try_from(content.len()).unwrap_or(i64::MAX)),
            "attachment size: {uploaded}"
        );

        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        anyhow::ensure!(
            listed_messages(&listed)?[0]["attachment_name"].as_str() == Some("nota.txt"),
            "metadata must be listed for the peer: {listed}"
        );

        let (status, headers, bytes) =
            download_attachment(app.clone(), &bob.token, &conversation_id, &message_id).await?;
        anyhow::ensure!(status == StatusCode::OK, "download: {status}");
        anyhow::ensure!(bytes == content, "downloaded bytes differ");
        anyhow::ensure!(
            headers
                .get("content-type")
                .and_then(|value| value.to_str().ok())
                == Some("text/plain"),
            "content-type must be preserved"
        );

        let (status, _, _) =
            download_attachment(app.clone(), &carol.token, &conversation_id, &message_id).await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-participant download must be forbidden: {status}"
        );

        let (status, body) = upload_attachment(
            app.clone(),
            &bob.token,
            &conversation_id,
            &message_id,
            b"hijack",
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-author upload must be forbidden: {status} {body}"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 169)"]
    async fn db_dm_attachment_replace_and_delete_cleanup() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        // 184: author needs message:delete for the cleanup delete below.
        let alice = seed_actor(
            &state,
            &config,
            &org,
            "alice",
            serde_json::json!(["message:write", "message:delete", "file:write"]),
        )
        .await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let message =
            send_message(app.clone(), &alice.token, &conversation_id, "substituir").await?;
        let message_id = message_id(&message)?;

        let (status, first) = upload_attachment(
            app.clone(),
            &alice.token,
            &conversation_id,
            &message_id,
            b"primeiro",
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "first upload: {status} {first}");
        let first_path = attachment_path(&state, &message_id).await?;

        let (status, second) = upload_attachment(
            app.clone(),
            &alice.token,
            &conversation_id,
            &message_id,
            b"segundo",
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "second upload: {status} {second}");
        let second_path = attachment_path(&state, &message_id).await?;
        anyhow::ensure!(first_path != second_path, "replacement must use a new path");
        anyhow::ensure!(
            state
                .file_service
                .read_dm_attachment(&first_path)
                .await
                .is_err(),
            "replaced bytes must be removed"
        );

        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::NO_CONTENT, "delete: {status} {body}");
        anyhow::ensure!(
            state
                .file_service
                .read_dm_attachment(&second_path)
                .await
                .is_err(),
            "deleted message must remove its bytes"
        );

        Ok(())
    }
    async fn unread_dm_notifications(
        state: &AppState,
        org_id: Uuid,
        user_id: Uuid,
    ) -> anyhow::Result<Vec<(Uuid, Option<String>)>> {
        let rows = sqlx::query_as::<_, (Uuid, Option<String>)>(
            "SELECT target_id, target_url
             FROM notifications
             WHERE organization_id = $1 AND user_id = $2
               AND event_type = 'DirectMessage' AND is_read = false",
        )
        .bind(org_id)
        .bind(user_id)
        .fetch_all(&*state.db_pool)
        .await?;
        Ok(rows)
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 170)"]
    async fn db_dm_message_notifies_peer_once_per_conversation() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let bob = seed_member(&state, &config, &org, &role, "bob").await?;
        let app = dms_app(state.clone());

        let (status, created) = create_dm(app.clone(), &alice.token, bob.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;
        let conversation_uuid = Uuid::parse_str(&conversation_id)?;

        let _ = send_message(app.clone(), &alice.token, &conversation_id, "primeira").await?;
        let pending = unread_dm_notifications(&state, org.id, bob.user.id).await?;
        anyhow::ensure!(pending.len() == 1, "expected one notification: {pending:?}");
        anyhow::ensure!(
            pending[0].0 == conversation_uuid,
            "target must be the conversation: {pending:?}"
        );
        anyhow::ensure!(
            pending[0].1.as_deref() == Some("/dms"),
            "target url: {:?}",
            pending[0].1
        );

        let _ = send_message(app.clone(), &alice.token, &conversation_id, "segunda").await?;
        anyhow::ensure!(
            unread_dm_notifications(&state, org.id, bob.user.id)
                .await?
                .len()
                == 1,
            "unread notifications must be deduplicated per conversation"
        );
        anyhow::ensure!(
            unread_dm_notifications(&state, org.id, alice.user.id)
                .await?
                .is_empty(),
            "the author must not be notified"
        );

        let _ = sqlx::query(
            "UPDATE notifications SET is_read = true WHERE organization_id = $1 AND user_id = $2",
        )
        .bind(org.id)
        .bind(bob.user.id)
        .execute(&*state.db_pool)
        .await?;
        let _ = send_message(app.clone(), &alice.token, &conversation_id, "terceira").await?;
        anyhow::ensure!(
            unread_dm_notifications(&state, org.id, bob.user.id)
                .await?
                .len()
                == 1,
            "a new message after reading must notify again"
        );

        Ok(())
    }

    /// Seeds an actor in an existing org with explicit role permissions (184).
    async fn seed_actor(
        state: &AppState,
        config: &Config,
        org: &Organization,
        label: &str,
        permissions: Value,
    ) -> anyhow::Result<Seed> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user_repo = PgUserRepository::new((*state.db_pool).clone());
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let session_repo = PgSessionRepository::new((*state.db_pool).clone());
        let user = user_repo
            .create(User::new(
                &format!("dm-{label}-{uniq}@example.test"),
                &format!("DM {label} User"),
            ))
            .await?;
        let mut role = Role::new(org.id, &format!("Actor184-{label}"));
        role.permissions = permissions;
        let role = role_repo.create(role).await?;
        let _ = membership_repo
            .create(Membership::new(user.id, org.id, role.id))
            .await?;
        let jti = format!("jti-184-{}", Uuid::now_v7());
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
        Ok(Seed { user, token })
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 184)"]
    #[expect(
        clippy::too_many_lines,
        reason = "one scenario covers Viewer denial, member matrix and peer rules"
    )]
    async fn db_viewer_participant_cannot_write_dms() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let (org, role) = seed_org(&state, &Uuid::now_v7().simple().to_string()).await?;
        let alice = seed_member(&state, &config, &org, &role, "alice").await?;
        let viewer = seed_actor(
            &state,
            &config,
            &org,
            "viewer",
            serde_json::json!(["message:read", "file:read"]),
        )
        .await?;
        let admin = seed_actor(&state, &config, &org, "admin", serde_json::json!(["*"])).await?;
        let app = dms_app(state.clone());

        // Alice (production Member) opens the conversation with the Viewer.
        let (status, created) = create_dm(app.clone(), &alice.token, viewer.user.id).await?;
        anyhow::ensure!(status == StatusCode::OK, "create: {status} {created}");
        let conversation_id = conversation_id(&created)?;

        // Viewer can read the conversation but cannot post (184).
        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &viewer.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "viewer list: {status} {listed}");

        let (status, body) = authed_json(
            app.clone(),
            "POST",
            format!("/dms/{conversation_id}/messages"),
            &viewer.token,
            Some(serde_json::json!({ "content": "intrusa" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer post must be 403: {status} {body}"
        );

        // Alice posts; Viewer still cannot edit/delete/attach own-less content,
        // and cannot compose at all — his own message cannot exist, so verify
        // the member matrix on Alice's message instead.
        let message = send_message(app.clone(), &alice.token, &conversation_id, "da alice").await?;
        let message_id = message_id(&message)?;

        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &viewer.token,
            Some(serde_json::json!({ "content": "hackeada" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer edit (non-author) must be 403: {status} {body}"
        );

        // Member (alice) edits own message (message:write is in the edit list).
        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &alice.token,
            Some(serde_json::json!({ "content": "editada" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "member edit: {status} {body}");

        // Member without message:delete cannot delete her own DM (184) —
        // same regime as channels; admin bypasses authorship+permission.
        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "member delete without message:delete must be 403: {status} {body}"
        );

        // Attachment: viewer (non-author) is forbidden; admin cannot attach
        // to another's message either (authorship gate precedes permission).
        let (status, _) = upload_attachment(
            app.clone(),
            &viewer.token,
            &conversation_id,
            &message_id,
            b"x",
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-author upload must be forbidden: {status}"
        );

        // Admin is not a participant of this conversation, so the delete is
        // refused at the participant gate (403) before authorship/permission —
        // DM peers (admin or not) never moderate each other's messages.
        let (status, body) = authed_json(
            app.clone(),
            "DELETE",
            format!("/dms/{conversation_id}/messages/{message_id}"),
            &admin.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "non-participant admin delete must be 403: {status} {body}"
        );

        // The message survives all denied attempts.
        let (status, listed) = authed_json(
            app.clone(),
            "GET",
            format!("/dms/{conversation_id}/messages"),
            &viewer.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK
                && listed_messages(&listed)?
                    .iter()
                    .any(|m| m["id"].as_str() == Some(message_id.as_str())),
            "message must survive denied attempts: {status} {listed}"
        );

        // M1 (184 ACR): author-side denials. A Viewer-authored message cannot
        // be created via the API (post is denied above), so seed one by SQL —
        // the Viewer as AUTHOR must still be denied edit and attach.
        let viewer_msg_id = Uuid::now_v7();
        let _ = sqlx::query(
            "INSERT INTO dm_messages (id, organization_id, conversation_id, sender_id, content, created_at, updated_at) \
             VALUES ($1,$2,$3,$4,'viewer msg',now(),now())",
        )
        .bind(viewer_msg_id)
        .bind(org.id)
        .bind(Uuid::parse_str(&conversation_id)?)
        .bind(viewer.user.id)
        .execute(&*state.db_pool)
        .await?;

        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{conversation_id}/messages/{viewer_msg_id}"),
            &viewer.token,
            Some(serde_json::json!({ "content": "editada pelo viewer" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "author without edit/write must be 403: {status} {body}"
        );

        let (status, _) = upload_attachment(
            app.clone(),
            &viewer.token,
            &conversation_id,
            &viewer_msg_id.to_string(),
            b"x",
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "author without file:write must be forbidden on attach: {status}"
        );

        // Admin as AUTHOR succeeds on edit (wildcard satisfies every list);
        // the admin must be a participant, so open admin<->alice first.
        assert_admin_author_can_edit(&state, &config, &admin, &alice).await?;
        Ok(())
    }

    async fn assert_admin_author_can_edit(
        state: &AppState,
        config: &Config,
        admin: &Seed,
        alice: &Seed,
    ) -> anyhow::Result<()> {
        let app = dms_app(state.clone());
        let _ = config;
        let (status, created2) = create_dm(app.clone(), &admin.token, alice.user.id).await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "admin create: {status} {created2}"
        );
        let admin_conv_id = conversation_id(&created2)?;
        let admin_msg = send_message(app.clone(), &admin.token, &admin_conv_id, "do admin").await?;
        let admin_msg_id = message_id(&admin_msg)?;
        let (status, body) = authed_json(
            app.clone(),
            "PATCH",
            format!("/dms/{admin_conv_id}/messages/{admin_msg_id}"),
            &admin.token,
            Some(serde_json::json!({ "content": "editada pelo admin" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK,
            "admin author edit: {status} {body}"
        );
        Ok(())
    }
}
