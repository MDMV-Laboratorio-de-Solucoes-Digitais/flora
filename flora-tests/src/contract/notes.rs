//! DB-gated contract tests for note endpoints (cycle 172).

#[cfg(test)]
mod db {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use chrono::{Duration, Utc};
    use flora_api::routes::notes::create_notes_router;
    use flora_api::state::AppState;
    use flora_core::config::Config;
    use flora_core::migrations::run_migrations;
    use flora_core::models::{Membership, Organization, Role, Session, User, Workspace};
    use flora_core::repositories::{
        PgMembershipRepository, PgOrganizationRepository, PgRoleRepository, PgSessionRepository,
        PgUserRepository, PgWorkspaceRepository,
    };
    use flora_core::traits::{
        MembershipRepository, OrganizationRepository, RoleRepository, SessionRepository,
        UserRepository, WorkspaceRepository,
    };
    use flora_core::utils::jwt::{FloraClaims, encode_token};
    use serde_json::{Value, json};
    use sqlx::PgPool;
    use tower::ServiceExt;
    use uuid::Uuid;

    use super::super::auth::make_test_state;

    struct Seed {
        workspace_id: String,
        org_id: Uuid,
        token: String,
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
        run_migrations(&pool).await?;
        let config = Config::default();
        Ok(Some((make_test_state(pool, &config), config)))
    }

    async fn seed_member(state: &AppState, config: &Config) -> anyhow::Result<Seed> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user = PgUserRepository::new((*state.db_pool).clone())
            .create(User::new(&format!("note-{uniq}@example.test"), "Note User"))
            .await?;
        let org = PgOrganizationRepository::new((*state.db_pool).clone())
            .create(Organization::new(
                &format!("NoteOrg {uniq}"),
                &format!("noteorg-{uniq}"),
            ))
            .await?;
        let mut role = Role::new(org.id, "Owner");
        role.permissions = json!(["*"]);
        let role = PgRoleRepository::new((*state.db_pool).clone())
            .create(role)
            .await?;
        let _membership = PgMembershipRepository::new((*state.db_pool).clone())
            .create(Membership::new(user.id, org.id, role.id))
            .await?;
        let workspace = PgWorkspaceRepository::new((*state.db_pool).clone())
            .create(Workspace::new(org.id, &format!("WS {uniq}"), None))
            .await?;
        let jti = format!("jti-{}", Uuid::now_v7());
        let now = Utc::now();
        let _session = PgSessionRepository::new((*state.db_pool).clone())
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
        let token = encode_token(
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
            workspace_id: workspace.id.to_string(),
            org_id: org.id,
            token,
        })
    }

    /// Seeds a read-only Viewer in an existing org (cycle 177): membership
    /// without any write permission.
    async fn seed_viewer(
        state: &AppState,
        config: &Config,
        org_id: Uuid,
    ) -> anyhow::Result<String> {
        seed_actor_with_permissions(state, config, org_id, json!(["workspace:read"]))
            .await
            .map(|(_, token)| token)
    }

    /// Seeds an actor in an existing org with the given role permissions (177).
    async fn seed_actor_with_permissions(
        state: &AppState,
        config: &Config,
        org_id: Uuid,
        permissions: Value,
    ) -> anyhow::Result<(Uuid, String)> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user = PgUserRepository::new((*state.db_pool).clone())
            .create(User::new(
                &format!("note-viewer-{uniq}@example.test"),
                "Note Viewer",
            ))
            .await?;
        let mut role = Role::new(org_id, "Viewer");
        role.permissions = permissions;
        let role = PgRoleRepository::new((*state.db_pool).clone())
            .create(role)
            .await?;
        let _membership = PgMembershipRepository::new((*state.db_pool).clone())
            .create(Membership::new(user.id, org_id, role.id))
            .await?;
        let jti = format!("jti-{}", Uuid::now_v7());
        let now = Utc::now();
        let _session = PgSessionRepository::new((*state.db_pool).clone())
            .create(Session {
                id: Uuid::now_v7(),
                user_id: user.id,
                organization_id: org_id,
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
        let user_id = user.id;
        Ok((
            user_id,
            encode_token(
                &FloraClaims::new(
                    user_id,
                    jti,
                    org_id,
                    &user.email,
                    config.app.session_ttl_secs,
                ),
                &config.app.jwt_secret,
            ),
        ))
    }

    fn app(state: AppState) -> axum::Router {
        create_notes_router().with_state(state)
    }

    async fn call(
        state: AppState,
        method: &str,
        uri: &str,
        token: &str,
        body: Option<Value>,
    ) -> anyhow::Result<(StatusCode, Value)> {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("Authorization", format!("Bearer {token}"));
        if body.is_some() {
            builder = builder.header("Content-Type", "application/json");
        }
        let payload = body.map_or_else(Body::empty, |value| Body::from(value.to_string()));
        let resp = app(state).oneshot(builder.body(payload)?).await?;
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap_or_default();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Ok((status, json))
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 172)"]
    #[expect(
        clippy::too_many_lines,
        reason = "one scenario covers CRUD, validation boundaries and soft delete"
    )]
    async fn db_note_crud_roundtrip_within_workspace() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let alice = seed_member(&state, &config).await?;

        let (status, created) = call(
            state.clone(),
            "POST",
            "/",
            &alice.token,
            Some(json!({
                "workspace_id": alice.workspace_id,
                "title": "Runbook",
                "content": "# Passo 1\n- subir"
            })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "create: {status} {created}");
        let note_id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing note id: {created}"))?
            .to_string();

        let (status, listed) = call(
            state.clone(),
            "GET",
            &format!("/?workspace_id={}", alice.workspace_id),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "list: {status} {listed}");
        anyhow::ensure!(
            listed.as_array().is_some_and(|items| items.len() == 1)
                && listed[0]["title"] == "Runbook",
            "list: {listed}"
        );

        let (status, fetched) = call(
            state.clone(),
            "GET",
            &format!("/{note_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "get: {status} {fetched}");
        anyhow::ensure!(fetched["content"] == "# Passo 1\n- subir", "get: {fetched}");

        let (status, updated) = call(
            state.clone(),
            "PATCH",
            &format!("/{note_id}"),
            &alice.token,
            Some(json!({ "content": "atualizado" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "patch: {status} {updated}");
        anyhow::ensure!(updated["content"] == "atualizado", "patch: {updated}");

        let (status, invalid) = call(
            state.clone(),
            "POST",
            "/",
            &alice.token,
            Some(json!({ "workspace_id": alice.workspace_id, "title": "" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "empty title must be rejected: {status} {invalid}"
        );

        let (status, oversized) = call(
            state.clone(),
            "PATCH",
            &format!("/{note_id}"),
            &alice.token,
            Some(json!({ "content": "x".repeat(50_001) })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "oversized content must be rejected: {status} {oversized}"
        );

        let (status, blank) = call(
            state.clone(),
            "POST",
            "/",
            &alice.token,
            Some(json!({ "workspace_id": alice.workspace_id, "title": "   " })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "whitespace-only title must be rejected: {status} {blank}"
        );

        let (status, _) = call(
            state.clone(),
            "DELETE",
            &format!("/{note_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::NO_CONTENT, "delete: {status}");
        let (status, after_delete) = call(
            state.clone(),
            "PATCH",
            &format!("/{note_id}"),
            &alice.token,
            Some(json!({ "title": "depois" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "patch after delete must be 404: {status} {after_delete}"
        );
        let (status, gone) = call(
            state.clone(),
            "GET",
            &format!("/{note_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "deleted note must be gone: {status} {gone}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 172)"]
    async fn db_note_isolated_by_organization() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let alice = seed_member(&state, &config).await?;
        let bob = seed_member(&state, &config).await?;

        let (status, created) = call(
            state.clone(),
            "POST",
            "/",
            &alice.token,
            Some(json!({ "workspace_id": alice.workspace_id, "title": "privada" })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "create: {status} {created}");
        let note_id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing note id: {created}"))?
            .to_string();

        let (status, body) = call(
            state.clone(),
            "GET",
            &format!("/{note_id}"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "cross-org get must be 404: {status} {body}"
        );
        let (status, body) = call(
            state.clone(),
            "PATCH",
            &format!("/{note_id}"),
            &bob.token,
            Some(json!({ "title": "hijack" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "cross-org patch must be 404: {status} {body}"
        );
        let (status, body) = call(
            state.clone(),
            "DELETE",
            &format!("/{note_id}"),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::NOT_FOUND,
            "cross-org delete must be 404: {status} {body}"
        );
        let (status, body) = call(
            state.clone(),
            "GET",
            &format!("/?workspace_id={}", alice.workspace_id),
            &bob.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::UNPROCESSABLE_ENTITY,
            "foreign workspace selector must be rejected: {status} {body}"
        );

        let (status, kept) = call(
            state.clone(),
            "GET",
            &format!("/{note_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK && kept["title"] == "privada",
            "note must survive foreign attempts: {status} {kept}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 177)"]
    #[expect(
        clippy::too_many_lines,
        reason = "one scenario covers Viewer denial, reads and the Member matrix"
    )]
    async fn db_viewer_cannot_write_or_delete_notes() -> anyhow::Result<()> {
        let Some((state, config)) = db_state().await? else {
            return Ok(());
        };
        let alice = seed_member(&state, &config).await?;
        let viewer_token = seed_viewer(&state, &config, alice.org_id).await?;

        let (status, created) = call(
            state.clone(),
            "POST",
            "/",
            &alice.token,
            Some(json!({
                "workspace_id": alice.workspace_id,
                "title": "Comprometida"
            })),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::CREATED, "create: {status} {created}");
        let note_id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing note id: {created}"))?
            .to_string();

        // Viewer can read (membership) but cannot write or delete (177).
        let (status, listed) = call(
            state.clone(),
            "GET",
            &format!("/?workspace_id={}", alice.workspace_id),
            &viewer_token,
            None,
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "viewer list: {status} {listed}");

        let (status, body) = call(
            state.clone(),
            "POST",
            "/",
            &viewer_token,
            Some(json!({
                "workspace_id": alice.workspace_id,
                "title": "intrusa"
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer create must be 403: {status} {body}"
        );

        let (status, body) = call(
            state.clone(),
            "PATCH",
            &format!("/{note_id}"),
            &viewer_token,
            Some(json!({ "title": "hackeada" })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer patch must be 403: {status} {body}"
        );

        let (status, body) = call(
            state.clone(),
            "DELETE",
            &format!("/{note_id}"),
            &viewer_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "viewer delete must be 403: {status} {body}"
        );

        let (status, kept) = call(
            state.clone(),
            "GET",
            &format!("/{note_id}"),
            &alice.token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::OK && kept["title"] == "Comprometida",
            "note must survive viewer attempts: {status} {kept}"
        );

        // Member matrix (177): writer creates but cannot delete.
        let (_member_id, member_token) =
            seed_actor_with_permissions(&state, &config, alice.org_id, json!(["workspace:write"]))
                .await?;
        let (status, created) = call(
            state.clone(),
            "POST",
            "/",
            &member_token,
            Some(json!({
                "workspace_id": alice.workspace_id,
                "title": "Nota do membro"
            })),
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::CREATED,
            "member create must succeed: {status} {created}"
        );
        let member_note_id = created["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing member note id: {created}"))?
            .to_string();
        let (status, body) = call(
            state.clone(),
            "DELETE",
            &format!("/{member_note_id}"),
            &member_token,
            None,
        )
        .await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN,
            "member delete must be 403: {status} {body}"
        );
        Ok(())
    }
}
