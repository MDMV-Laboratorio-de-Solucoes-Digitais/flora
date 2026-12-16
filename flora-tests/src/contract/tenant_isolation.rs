//! Cross-tenant isolation contracts (cycle 167).
//!
//! Every contract here seeds two independent tenants (A and B) and proves that
//! A never observes B through Postgres RLS or through the HTTP surfaces. The
//! tests are DB-gated (`#[ignore]`) like the rest of `contract/*`.

#[cfg(test)]
mod db {
    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use chrono::{Duration, Utc};
    use flora_api::routes::{
        org::create_org_router, search::create_search_router, tasks::create_tasks_router,
        workspace::create_workspace_router,
    };
    use flora_api::state::AppState;
    use flora_core::config::Config;
    use flora_core::migrations::run_migrations;
    use flora_core::models::{
        Membership, Notification, NotificationType, Organization, Role, Session, Task, User,
        Workspace,
    };
    use flora_core::repositories::{
        PgMembershipRepository, PgNotificationRepository, PgOrganizationRepository,
        PgRoleRepository, PgSessionRepository, PgTaskRepository, PgUserRepository,
        PgWorkspaceRepository,
    };
    use flora_core::rls::begin_tenant;
    use flora_core::traits::{
        MembershipRepository, NotificationRepository, OrganizationRepository, RoleRepository,
        SessionRepository, TaskRepository, UserRepository, WorkspaceRepository,
    };
    use flora_core::utils::jwt::{FloraClaims, encode_token};
    use serde_json::Value;
    use sqlx::{Connection, PgConnection, PgPool};
    use tower::ServiceExt;
    use uuid::Uuid;

    use super::super::auth::make_test_state;

    /// Role used to prove RLS as a non-owner, non-superuser principal.
    const APP_ROLE: &str = "flora_rls_contract_app";

    /// Every tenant table the RLS migration must cover.
    const TENANT_TABLES: [&str; 14] = [
        "organizations",
        "users",
        "memberships",
        "roles",
        "workspaces",
        "channels",
        "messages",
        "tasks",
        "files",
        "notifications",
        "sessions",
        "dm_conversations",
        "dm_messages",
        "notes",
    ];

    struct Seed {
        user_id: Uuid,
        org_id: Uuid,
        workspace_id: Uuid,
        token: String,
    }

    fn database_url() -> anyhow::Result<String> {
        std::env::var("FLORA_DATABASE__POSTGRES_URL")
            .ok()
            .or_else(|| std::env::var("DATABASE_URL").ok())
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "FLORA_DATABASE__POSTGRES_URL/DATABASE_URL required for DB contract tests"
                )
            })
    }

    async fn db_state() -> anyhow::Result<(AppState, Config)> {
        let pool = PgPool::connect(&database_url()?).await?;
        run_migrations(&pool).await?;
        let config = Config::default();
        Ok((make_test_state(pool, &config), config))
    }

    async fn seed_member(state: &AppState, config: &Config) -> anyhow::Result<Seed> {
        let uniq = Uuid::now_v7().simple().to_string();
        let user = PgUserRepository::new((*state.db_pool).clone())
            .create(User::new(
                &format!("tenant-{uniq}@example.test"),
                "Tenant User",
            ))
            .await?;
        let org = PgOrganizationRepository::new((*state.db_pool).clone())
            .create(Organization::new(
                &format!("Tenant Org {uniq}"),
                &format!("tenant-org-{uniq}"),
            ))
            .await?;
        let role = PgRoleRepository::new((*state.db_pool).clone())
            .create(Role::new(org.id, "Owner"))
            .await?;
        let _membership = PgMembershipRepository::new((*state.db_pool).clone())
            .create(Membership::new(user.id, org.id, role.id))
            .await?;
        let workspace = PgWorkspaceRepository::new((*state.db_pool).clone())
            .create(Workspace::new(org.id, &format!("Tenant WS {uniq}"), None))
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
            user_id: user.id,
            org_id: org.id,
            workspace_id: workspace.id,
            token,
        })
    }

    async fn seed_task(state: &AppState, seed: &Seed, title: &str) -> anyhow::Result<Task> {
        let mut task = Task::new(seed.workspace_id, seed.org_id, seed.user_id, title);
        task.assignee_id = Some(seed.user_id);
        Ok(PgTaskRepository::new((*state.db_pool).clone())
            .create(task)
            .await?)
    }

    async fn authed(
        router: Router,
        token: &str,
        method: &str,
        uri: &str,
    ) -> anyhow::Result<(StatusCode, Value)> {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("Authorization", format!("Bearer {token}"))
            .body(Body::empty())?;
        let response = router.oneshot(request).await?;
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Ok((status, json))
    }

    /// Creates the least-privilege role used by the RLS contracts.
    async fn ensure_app_role(pool: &PgPool) -> anyhow::Result<()> {
        let _ = sqlx::query(
            "DO $$
             BEGIN
                 IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_rls_contract_app') THEN
                     CREATE ROLE flora_rls_contract_app
                         NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS;
                 END IF;
             END $$;",
        )
        .execute(pool)
        .await?;
        let _ = sqlx::query(
            "GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public
             TO flora_rls_contract_app",
        )
        .execute(pool)
        .await?;
        let _ = sqlx::query(
            "GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO flora_rls_contract_app",
        )
        .execute(pool)
        .await?;
        Ok(())
    }

    async fn set_app_role(conn: &mut PgConnection) -> anyhow::Result<()> {
        let _ = sqlx::query("SET LOCAL ROLE flora_rls_contract_app")
            .execute(&mut *conn)
            .await?;
        Ok(())
    }

    /// Creates the dedicated definer role if absent and normalizes its
    /// attributes. Tests call this on a raw pool BEFORE `db_state()` runs
    /// migrations, so the migration's own guarded block is what must transfer
    /// function ownership; on a shared DB where an earlier leg already ran
    /// the migrations, the role and transfer already exist (same assertions).
    async fn ensure_secdef_role(pool: &PgPool) -> anyhow::Result<()> {
        let _ = sqlx::query(
            "DO $$
             BEGIN
                 IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_secdef') THEN
                     CREATE ROLE flora_secdef NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE BYPASSRLS;
                 END IF;
                 ALTER ROLE flora_secdef NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE BYPASSRLS;
             END $$;",
        )
        .execute(pool)
        .await?;
        Ok(())
    }

    /// Grants the contract app role EXECUTE on the lookup functions.
    /// Ownership and the definer's table SELECTs are the migration's (or the
    /// bootstrap script's) job and are asserted by the contract, not granted
    /// here — granting them test-side would mask a missing migration grant.
    async fn grant_secdef_lookups(pool: &PgPool) -> anyhow::Result<()> {
        let _ = sqlx::query(
            "DO $$
             DECLARE fn RECORD;
             BEGIN
                 FOR fn IN
                     SELECT p.oid::regprocedure AS sig
                     FROM pg_proc p
                     JOIN pg_namespace n ON n.oid = p.pronamespace
                     WHERE n.nspname = 'public'
                       AND p.proname IN (
                           'flora_lookup_session_by_jti',
                           'flora_lookup_user_by_oidc_subject',
                           'flora_lookup_user_by_email',
                           'flora_lookup_user_for_password_auth',
                           'flora_lookup_membership',
                           'flora_lookup_memberships_by_user',
                           'flora_lookup_org_by_idp'
                       )
                 LOOP
                     EXECUTE format(
                         'GRANT EXECUTE ON FUNCTION %s TO flora_rls_contract_app',
                         fn.sig
                     );
                 END LOOP;
             END $$;",
        )
        .execute(pool)
        .await?;
        Ok(())
    }

    struct SecdefSeed {
        user_id: Uuid,
        org_id: Uuid,
        email: String,
        sub: String,
        idp_org: String,
        jti: String,
    }

    async fn seed_secdef_fixture(
        state: &AppState,
        config: &Config,
        pool: &PgPool,
    ) -> anyhow::Result<SecdefSeed> {
        let seed = seed_member(state, config).await?;
        let user_repo = PgUserRepository::new(pool.clone());
        let user = user_repo
            .find_by_id(seed.user_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("seeded user missing"))?;
        let stored = user_repo
            .set_password_hash_if_absent(seed.user_id, "$argon2id$contract-test-hash", Utc::now())
            .await?;
        anyhow::ensure!(stored, "seeded user must accept a password hash");
        let sub = format!("secdef-sub-{}", Uuid::now_v7().simple());
        let idp_org = format!("secdef-org-{}", Uuid::now_v7().simple());
        let _ = sqlx::query("UPDATE users SET oidc_subject = $1 WHERE id = $2")
            .bind(&sub)
            .bind(seed.user_id)
            .execute(pool)
            .await?;
        let _ = sqlx::query("UPDATE organizations SET idp_org_id = $1 WHERE id = $2")
            .bind(&idp_org)
            .bind(seed.org_id)
            .execute(pool)
            .await?;
        let claims = flora_core::utils::jwt::decode_token(&seed.token, &config.app.jwt_secret)?;
        Ok(SecdefSeed {
            user_id: seed.user_id,
            org_id: seed.org_id,
            email: user.email,
            sub,
            idp_org,
            jti: claims.jti,
        })
    }

    async fn assert_secdef_lookups(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        fx: &SecdefSeed,
    ) -> anyhow::Result<()> {
        // Negative control: direct table reads see nothing without a GUC.
        let direct_session: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM sessions WHERE jti = $1")
                .bind(&fx.jti)
                .fetch_optional(&mut **tx)
                .await?;
        anyhow::ensure!(direct_session.is_none(), "direct session read leaked");
        let direct_user: Option<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
            .bind(&fx.email)
            .fetch_optional(&mut **tx)
            .await?;
        anyhow::ensure!(direct_user.is_none(), "direct user read leaked");
        let direct_memberships: i64 =
            sqlx::query_scalar("SELECT count(*) FROM memberships WHERE user_id = $1")
                .bind(fx.user_id)
                .fetch_one(&mut **tx)
                .await?;
        anyhow::ensure!(direct_memberships == 0, "direct membership read leaked");
        // Definer lookups resolve without a GUC.
        let found_user: Option<Uuid> =
            sqlx::query_scalar("SELECT user_id FROM flora_lookup_session_by_jti($1)")
                .bind(&fx.jti)
                .fetch_optional(&mut **tx)
                .await?;
        anyhow::ensure!(found_user == Some(fx.user_id), "session lookup failed");
        let wrong_jti: Option<Uuid> =
            sqlx::query_scalar("SELECT user_id FROM flora_lookup_session_by_jti($1)")
                .bind("no-such-jti")
                .fetch_optional(&mut **tx)
                .await?;
        anyhow::ensure!(wrong_jti.is_none(), "unknown jti must not resolve");
        let hash_by_email: Option<Option<String>> =
            sqlx::query_scalar("SELECT password_hash FROM flora_lookup_user_by_email($1)")
                .bind(&fx.email)
                .fetch_optional(&mut **tx)
                .await?;
        anyhow::ensure!(
            matches!(hash_by_email, Some(None)),
            "no-secret lookup must return NULL hash: {hash_by_email:?}"
        );
        let hash_by_sub: Option<Option<String>> =
            sqlx::query_scalar("SELECT password_hash FROM flora_lookup_user_by_oidc_subject($1)")
                .bind(&fx.sub)
                .fetch_optional(&mut **tx)
                .await?;
        anyhow::ensure!(
            matches!(hash_by_sub, Some(None)),
            "subject lookup must return NULL hash: {hash_by_sub:?}"
        );
        let real_hash: Option<Option<String>> =
            sqlx::query_scalar("SELECT password_hash FROM flora_lookup_user_for_password_auth($1)")
                .bind(&fx.email)
                .fetch_optional(&mut **tx)
                .await?;
        anyhow::ensure!(
            matches!(&real_hash, Some(Some(hash)) if hash.as_str() == "$argon2id$contract-test-hash"),
            "password-auth lookup must return the stored hash: {real_hash:?}"
        );
        let membership_role: Option<Uuid> =
            sqlx::query_scalar("SELECT role_id FROM flora_lookup_membership($1, $2)")
                .bind(fx.user_id)
                .bind(fx.org_id)
                .fetch_optional(&mut **tx)
                .await?;
        anyhow::ensure!(membership_role.is_some(), "membership lookup failed");
        let membership_count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM flora_lookup_memberships_by_user($1)")
                .bind(fx.user_id)
                .fetch_one(&mut **tx)
                .await?;
        anyhow::ensure!(
            membership_count == 1,
            "memberships-by-user count: {membership_count}"
        );
        let mapped_org: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM flora_lookup_org_by_idp($1)")
                .bind(&fx.idp_org)
                .fetch_optional(&mut **tx)
                .await?;
        anyhow::ensure!(mapped_org == Some(fx.org_id), "idp org lookup failed");
        Ok(())
    }

    async fn assert_secdef_denied(pool: &PgPool, fx: &SecdefSeed) -> anyhow::Result<()> {
        // A role without EXECUTE grant is denied on both sensitive lookups
        // (grant boundary proof).
        let _ = sqlx::query(
            "DO $$
             BEGIN
                 IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_secdef_denied') THEN
                     CREATE ROLE flora_secdef_denied NOLOGIN NOSUPERUSER NOBYPASSRLS;
                 END IF;
             END $$;",
        )
        .execute(pool)
        .await?;
        let mut tx = pool.begin().await?;
        let _ = sqlx::query("SET LOCAL ROLE flora_secdef_denied")
            .execute(&mut *tx)
            .await?;
        let denied_session =
            sqlx::query_scalar::<_, Uuid>("SELECT user_id FROM flora_lookup_session_by_jti($1)")
                .bind(&fx.jti)
                .fetch_optional(&mut *tx)
                .await;
        anyhow::ensure!(
            denied_session.is_err(),
            "ungranted role must be denied EXECUTE"
        );
        let denied_password =
            sqlx::query_scalar::<_, Uuid>("SELECT id FROM flora_lookup_user_for_password_auth($1)")
                .bind(&fx.email)
                .fetch_optional(&mut *tx)
                .await;
        anyhow::ensure!(
            denied_password.is_err(),
            "ungranted role must be denied password EXECUTE"
        );
        tx.rollback().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (spec 213)"]
    async fn db_secdef_lookups_without_guc() -> anyhow::Result<()> {
        // Pre-create the definer role so the migration's own guarded block
        // (not test-side SQL) is what transfers function ownership.
        let raw_pool = PgPool::connect(&database_url()?).await?;
        ensure_secdef_role(&raw_pool).await?;
        raw_pool.close().await;

        let (state, config) = db_state().await?;
        let pool = (*state.db_pool).clone();
        ensure_app_role(&pool).await?;
        grant_secdef_lookups(&pool).await?;
        let fx = seed_secdef_fixture(&state, &config, &pool).await?;
        let owned: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_proc p
             JOIN pg_roles r ON r.oid = p.proowner
             JOIN pg_namespace n ON n.oid = p.pronamespace
             WHERE n.nspname = 'public' AND p.proname LIKE 'flora_lookup_%'
               AND r.rolname = 'flora_secdef'",
        )
        .fetch_one(&pool)
        .await?;
        anyhow::ensure!(
            owned == 8,
            "migration must transfer all 8 lookup functions: {owned}"
        );
        let mut tx = pool.begin().await?;
        set_app_role(&mut tx).await?;
        assert_secdef_lookups(&mut tx, &fx).await?;
        tx.rollback().await?;
        assert_secdef_denied(&pool, &fx).await?;
        Ok(())
    }

    /// Grants the contract app role EXECUTE on the session-write and
    /// password-change definer functions (spec 214). Ownership and the
    /// definer's table UPDATEs are the migration's job, asserted by the contract.
    async fn grant_secdef_writes(pool: &PgPool) -> anyhow::Result<()> {
        let _ = sqlx::query(
            "GRANT EXECUTE ON FUNCTION flora_revoke_session_by_id(uuid) TO flora_rls_contract_app",
        )
        .execute(pool)
        .await?;
        let _ = sqlx::query(
            "GRANT EXECUTE ON FUNCTION flora_revoke_sessions_for_user_except(uuid, text) TO flora_rls_contract_app",
        )
        .execute(pool)
        .await?;
        let _ = sqlx::query(
            "GRANT EXECUTE ON FUNCTION flora_lookup_user_by_id_for_password_auth(uuid) TO flora_rls_contract_app",
        )
        .execute(pool)
        .await?;
        let _ = sqlx::query(
            "GRANT EXECUTE ON FUNCTION flora_replace_password_hash(uuid, text, text, timestamptz) TO flora_rls_contract_app",
        )
        .execute(pool)
        .await?;
        let _ = sqlx::query(
            "GRANT EXECUTE ON FUNCTION flora_bind_oidc_subject(uuid, text, timestamptz) TO flora_rls_contract_app",
        )
        .execute(pool)
        .await?;
        let _ = sqlx::query(
            "GRANT EXECUTE ON FUNCTION flora_insert_user(uuid, text, text, text, timestamptz, boolean, text, text, jsonb, boolean) TO flora_rls_contract_app",
        )
        .execute(pool)
        .await?;
        Ok(())
    }

    async fn assert_secdef_password_change(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        fx: &SecdefSeed,
    ) -> anyhow::Result<()> {
        // Password-change definer path (FR-010): lookup by id returns the
        // hash; CAS rejects a wrong expected hash and accepts the right one.
        let hash_by_id: Option<Option<String>> = sqlx::query_scalar(
            "SELECT password_hash FROM flora_lookup_user_by_id_for_password_auth($1)",
        )
        .bind(fx.user_id)
        .fetch_optional(&mut **tx)
        .await?;
        anyhow::ensure!(
            matches!(&hash_by_id, Some(Some(hash)) if hash.as_str() == "$argon2id$contract-test-hash"),
            "password-auth lookup by id must return the stored hash: {hash_by_id:?}"
        );
        let replaced_wrong: bool =
            sqlx::query_scalar("SELECT flora_replace_password_hash($1, $2, $3, $4)")
                .bind(fx.user_id)
                .bind("wrong-expected-hash")
                .bind("$argon2id$rotated-hash")
                .bind(Utc::now())
                .fetch_one(&mut **tx)
                .await?;
        anyhow::ensure!(!replaced_wrong, "CAS must reject a wrong expected hash");
        let replaced: bool =
            sqlx::query_scalar("SELECT flora_replace_password_hash($1, $2, $3, $4)")
                .bind(fx.user_id)
                .bind("$argon2id$contract-test-hash")
                .bind("$argon2id$rotated-hash")
                .bind(Utc::now())
                .fetch_one(&mut **tx)
                .await?;
        anyhow::ensure!(replaced, "CAS must accept the stored hash");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (spec 214)"]
    async fn db_secdef_session_writes_without_guc() -> anyhow::Result<()> {
        // Spec 214: session writes must work under FORCE RLS with no tenant
        // GUC — revocations via SECURITY DEFINER functions, preselection
        // session creation inside a TenantTx bound to the nil org.
        let raw_pool = PgPool::connect(&database_url()?).await?;
        ensure_secdef_role(&raw_pool).await?;
        raw_pool.close().await;

        let (state, config) = db_state().await?;
        let pool = (*state.db_pool).clone();
        ensure_app_role(&pool).await?;
        grant_secdef_lookups(&pool).await?;
        grant_secdef_writes(&pool).await?;
        let fx = seed_secdef_fixture(&state, &config, &pool).await?;

        // Extra active sessions for the same user: one org-scoped to keep,
        // one org-scoped to revoke, one nil-org preselection to revoke.
        let keep_id = Uuid::now_v7();
        let revoke_id = Uuid::now_v7();
        let nil_id = Uuid::now_v7();
        let keep_jti = format!("keep-{keep_id}");
        for (id, org_id, jti) in [
            (keep_id, fx.org_id, keep_jti.clone()),
            (revoke_id, fx.org_id, format!("revoke-{revoke_id}")),
            (nil_id, Uuid::nil(), format!("nil-{nil_id}")),
        ] {
            let _ = sqlx::query(
                "INSERT INTO sessions (id, user_id, organization_id, jti, expires_at, last_activity_at, is_active)
                 VALUES ($1, $2, $3, $4, now() + interval '1 hour', now(), true)",
            )
            .bind(id)
            .bind(fx.user_id)
            .bind(org_id)
            .bind(jti)
            .execute(&pool)
            .await?;
        }

        let mut tx = pool.begin().await?;
        set_app_role(&mut tx).await?;
        // Revoke by id works with no GUC (nil-org session included).
        let revoked_nil: bool = sqlx::query_scalar("SELECT flora_revoke_session_by_id($1)")
            .bind(nil_id)
            .fetch_one(&mut *tx)
            .await?;
        anyhow::ensure!(revoked_nil, "revoke by id must find the nil-org session");
        // Revoke-all-except revokes the org session and the seeded login
        // session, but spares the kept jti.
        let revoked_count: i64 =
            sqlx::query_scalar("SELECT flora_revoke_sessions_for_user_except($1, $2)")
                .bind(fx.user_id)
                .bind(&keep_jti)
                .fetch_one(&mut *tx)
                .await?;
        anyhow::ensure!(
            revoked_count == 2,
            "expected exactly the seeded + extra org sessions revoked: {revoked_count}"
        );
        // Preselection session creation inside a nil-bound tenant tx.
        let _ = sqlx::query(
            "SELECT set_config('app.current_organization_id', '00000000-0000-0000-0000-000000000000', true)",
        )
        .execute(&mut *tx)
        .await?;
        let session_repo = PgSessionRepository::new(pool.clone());
        let now = Utc::now();
        let created = session_repo
            .create_in_tx(
                &mut tx,
                Session {
                    id: Uuid::now_v7(),
                    user_id: fx.user_id,
                    organization_id: Uuid::nil(),
                    jti: format!("created-nil-{}", Uuid::now_v7()),
                    refresh_token_id: None,
                    id_token_hint: None,
                    client_ip: None,
                    user_agent: None,
                    expires_at: now + Duration::hours(1),
                    last_activity_at: now,
                    is_active: true,
                    created_at: now,
                    updated_at: now,
                },
            )
            .await?;
        anyhow::ensure!(
            created.organization_id.is_nil(),
            "created preselection session must carry the nil org"
        );
        assert_secdef_password_change(&mut tx, &fx).await?;
        tx.commit().await?;

        // Verify final flags as the superuser pool.
        for (id, expected_active, label) in [
            (nil_id, false, "nil-org session revoked"),
            (revoke_id, false, "org session revoked by except-jti sweep"),
            (keep_id, true, "kept session still active"),
        ] {
            let active: bool = sqlx::query_scalar("SELECT is_active FROM sessions WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await?;
            anyhow::ensure!(active == expected_active, "{label}");
        }
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (oidc secdef writes)"]
    async fn db_secdef_oidc_user_writes_without_guc() -> anyhow::Result<()> {
        // OIDC JIT provisioning writes must work under FORCE RLS with no
        // tenant GUC: insert a membership-less user and bind its subject
        // via SECURITY DEFINER functions (the pool-direct INSERT/UPDATE
        // are rejected by the membership-based WITH CHECK under flora_app).
        let raw_pool = PgPool::connect(&database_url()?).await?;
        ensure_secdef_role(&raw_pool).await?;
        raw_pool.close().await;

        let (state, _config) = db_state().await?;
        let pool = (*state.db_pool).clone();
        ensure_app_role(&pool).await?;
        grant_secdef_lookups(&pool).await?;
        grant_secdef_writes(&pool).await?;

        let mut tx = pool.begin().await?;
        set_app_role(&mut tx).await?;

        let inserted_id = Uuid::now_v7();
        let inserted_subject = format!("oidc-inserted-{inserted_id}");
        let inserted_email = format!("oidc-insert-{inserted_id}@example.test");
        let inserted: Vec<(Uuid, String, Option<String>)> = sqlx::query_as(
            "SELECT id, email, oidc_subject FROM flora_insert_user($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(inserted_id)
        .bind(&inserted_email)
        .bind(Some(inserted_subject.as_str()))
        .bind(None::<&str>)
        .bind(None::<chrono::DateTime<Utc>>)
        .bind(false)
        .bind("OIDC Write Test")
        .bind(None::<&str>)
        .bind(serde_json::json!({}))
        .bind(true)
        .fetch_all(&mut *tx)
        .await?;
        anyhow::ensure!(
            inserted.len() == 1
                && inserted[0].0 == inserted_id
                && inserted[0].2.as_deref() == Some(inserted_subject.as_str()),
            "definer insert must return the new membership-less user"
        );

        let looked_up: Option<(Uuid, String)> =
            sqlx::query_as("SELECT id, email FROM flora_lookup_user_by_oidc_subject($1)")
                .bind(&inserted_subject)
                .fetch_optional(&mut *tx)
                .await?;
        anyhow::ensure!(
            matches!(&looked_up, Some((id, email)) if *id == inserted_id && email == &inserted_email),
            "inserted user must be visible via the definer lookup in the same tx"
        );

        // Bind path: a second inserted user with no subject yet.
        let bind_id = Uuid::now_v7();
        let bind_subject = format!("oidc-bound-{bind_id}");
        let _ = sqlx::query(
            "SELECT id FROM flora_insert_user($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(bind_id)
        .bind(format!("oidc-bind-{bind_id}@example.test"))
        .bind(None::<&str>)
        .bind(None::<&str>)
        .bind(None::<chrono::DateTime<Utc>>)
        .bind(false)
        .bind("OIDC Bind Test")
        .bind(None::<&str>)
        .bind(serde_json::json!({}))
        .bind(true)
        .fetch_all(&mut *tx)
        .await?;

        let bound: bool = sqlx::query_scalar("SELECT flora_bind_oidc_subject($1, $2, $3)")
            .bind(bind_id)
            .bind(&bind_subject)
            .bind(Utc::now())
            .fetch_one(&mut *tx)
            .await?;
        anyhow::ensure!(bound, "first bind must succeed without a GUC");
        let rebound: bool = sqlx::query_scalar("SELECT flora_bind_oidc_subject($1, $2, $3)")
            .bind(bind_id)
            .bind(format!("oidc-rebind-{bind_id}"))
            .bind(Utc::now())
            .fetch_one(&mut *tx)
            .await?;
        anyhow::ensure!(!rebound, "second bind must be CAS-rejected");
        let missing: bool = sqlx::query_scalar("SELECT flora_bind_oidc_subject($1, $2, $3)")
            .bind(Uuid::now_v7())
            .bind("oidc-missing-subject")
            .bind(Utc::now())
            .fetch_one(&mut *tx)
            .await?;
        anyhow::ensure!(!missing, "bind of unknown user must be false");
        tx.commit().await?;

        let stored: Option<Option<String>> =
            sqlx::query_scalar("SELECT oidc_subject FROM users WHERE id = $1")
                .bind(bind_id)
                .fetch_optional(&pool)
                .await?;
        anyhow::ensure!(
            matches!(&stored, Some(Some(subject)) if subject == &bind_subject),
            "bound subject must persist after commit: {stored:?}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (oidc add-member visibility)"]
    async fn db_secdef_oidc_addmember_lookup_without_membership() -> anyhow::Result<()> {
        // Adding an existing pre-membership user (e.g. OIDC JIT-provisioned)
        // to an organization must find that user inside the tenant tx:
        // pool-direct SELECTs on `users` are invisible under FORCE RLS
        // (membership-based restrictive policy), so the lookup goes
        // through the SECURITY DEFINER function, and tenant-scoped
        // provisioning inserts through flora_insert_user in the same tx.
        let raw_pool = PgPool::connect(&database_url()?).await?;
        ensure_secdef_role(&raw_pool).await?;
        raw_pool.close().await;

        let (state, config) = db_state().await?;
        let pool = (*state.db_pool).clone();
        ensure_app_role(&pool).await?;
        grant_secdef_lookups(&pool).await?;
        grant_secdef_writes(&pool).await?;
        let seed = seed_member(&state, &config).await?;

        let pre_member_id = Uuid::now_v7();
        let pre_member_email = format!("oidc-premember-{pre_member_id}@example.test");
        let _ = sqlx::query(
            "INSERT INTO users (id, email, display_name) VALUES ($1, $2, 'OIDC Pre Member')",
        )
        .bind(pre_member_id)
        .bind(&pre_member_email)
        .execute(&pool)
        .await?;

        let mut tx = pool.begin().await?;
        set_app_role(&mut tx).await?;
        let _ = sqlx::query("SELECT set_config('app.current_organization_id', $1, true)")
            .bind(seed.org_id.to_string())
            .execute(&mut *tx)
            .await?;

        // Negative control: pool-direct read cannot see the row.
        let direct: Option<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
            .bind(&pre_member_email)
            .fetch_optional(&mut *tx)
            .await?;
        anyhow::ensure!(
            direct.is_none(),
            "pre-membership user must be invisible to pool-direct reads under FORCE RLS"
        );

        // Definer lookup used by find_by_email_in_tx finds it.
        let via_definer: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM flora_lookup_user_by_email($1)")
                .bind(&pre_member_email)
                .fetch_optional(&mut *tx)
                .await?;
        anyhow::ensure!(
            via_definer == Some(pre_member_id),
            "definer lookup must find the pre-membership user inside the tenant tx"
        );

        // Tenant-scoped provisioning insert (create_in_tx path) also works
        // in the same tx before any membership exists.
        let provisioned_id = Uuid::now_v7();
        let provisioned_email = format!("oidc-provisioned-{provisioned_id}@example.test");
        let inserted: Vec<Uuid> = sqlx::query_scalar(
            "SELECT id FROM flora_insert_user($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(provisioned_id)
        .bind(&provisioned_email)
        .bind(None::<&str>)
        .bind(Some("$argon2id$contract-test-hash"))
        .bind(Some(Utc::now()))
        .bind(true)
        .bind("OIDC Provisioned Test")
        .bind(None::<&str>)
        .bind(serde_json::json!({}))
        .bind(true)
        .fetch_all(&mut *tx)
        .await?;
        anyhow::ensure!(
            inserted == vec![provisioned_id],
            "definer insert inside the tenant tx must return the new user"
        );
        tx.commit().await?;

        let persisted: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE email = $1")
            .bind(&provisioned_email)
            .fetch_one(&pool)
            .await?;
        anyhow::ensure!(persisted == 1, "provisioned user must persist after commit");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_organizations_idp_org_id_is_unique() -> anyhow::Result<()> {
        let (state, _config) = db_state().await?;
        let repo = PgOrganizationRepository::new((*state.db_pool).clone());
        let uniq = Uuid::now_v7().simple().to_string();
        let idp_org_id = format!("idp-org-{uniq}");

        let first = repo
            .create(
                Organization::new("IdP Org A", &format!("idp-a-{uniq}"))
                    .with_idp_org_id(&idp_org_id),
            )
            .await?;
        let duplicate = repo
            .create(
                Organization::new("IdP Org B", &format!("idp-b-{uniq}"))
                    .with_idp_org_id(&idp_org_id),
            )
            .await;
        anyhow::ensure!(
            duplicate.is_err(),
            "duplicate idp_org_id must violate UNIQUE"
        );

        let resolved = repo.find_by_idp_org_id(&idp_org_id).await?;
        anyhow::ensure!(
            resolved.as_ref().map(|org| org.id) == Some(first.id),
            "idp_org_id must resolve to exactly the first tenant"
        );

        // NULL is not a tenant: legacy/bootstrap organizations keep working.
        let null_a = repo
            .create(Organization::new("No IdP A", &format!("noidp-a-{uniq}")))
            .await?;
        let null_b = repo
            .create(Organization::new("No IdP B", &format!("noidp-b-{uniq}")))
            .await?;
        anyhow::ensure!(
            null_a.idp_org_id.is_none() && null_b.idp_org_id.is_none(),
            "organizations without an IdP keep idp_org_id NULL"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_rls_tenant_tables_force_restrictive_policies() -> anyhow::Result<()> {
        let (state, _config) = db_state().await?;
        let pool = (*state.db_pool).clone();
        let tables: Vec<String> = TENANT_TABLES.iter().map(|t| (*t).to_string()).collect();

        let rows = sqlx::query_as::<_, (String, bool, bool)>(
            "SELECT c.relname, c.relrowsecurity, c.relforcerowsecurity
             FROM pg_class c
             JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname = 'public' AND c.relname = ANY($1)
             ORDER BY c.relname",
        )
        .bind(&tables)
        .fetch_all(&pool)
        .await?;
        anyhow::ensure!(
            rows.len() == TENANT_TABLES.len(),
            "expected {} tenant tables, found {}",
            TENANT_TABLES.len(),
            rows.len()
        );
        for (table, enabled, forced) in rows {
            anyhow::ensure!(enabled, "{table}: RLS not enabled");
            anyhow::ensure!(forced, "{table}: RLS not FORCEd");
        }

        for table in TENANT_TABLES {
            let restrictive: bool = sqlx::query_scalar(
                "SELECT EXISTS (
                     SELECT 1 FROM pg_policies
                     WHERE schemaname = 'public' AND tablename = $1
                       AND policyname = 'flora_tenant_isolation'
                       AND permissive = 'RESTRICTIVE'
                 )",
            )
            .bind(table)
            .fetch_one(&pool)
            .await?;
            anyhow::ensure!(restrictive, "{table}: missing RESTRICTIVE tenant policy");
        }

        // Inverse check: any table that carries organization_id must be in the
        // list above, so a future tenant table cannot silently skip the policy.
        let org_tables: Vec<String> = sqlx::query_scalar(
            "SELECT table_name FROM information_schema.columns
             WHERE table_schema = 'public' AND column_name = 'organization_id'",
        )
        .fetch_all(&pool)
        .await?;
        for table in org_tables {
            anyhow::ensure!(
                TENANT_TABLES.contains(&table.as_str()),
                "{table}: has organization_id but is missing from TENANT_TABLES"
            );
        }
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_rls_missing_guc_returns_no_rows_for_app_role() -> anyhow::Result<()> {
        let (state, _config) = db_state().await?;
        let pool = (*state.db_pool).clone();
        ensure_app_role(&pool).await?;

        let (is_super, bypasses): (bool, bool) =
            sqlx::query_as("SELECT rolsuper, rolbypassrls FROM pg_roles WHERE rolname = $1")
                .bind(APP_ROLE)
                .fetch_one(&pool)
                .await?;
        anyhow::ensure!(
            !is_super && !bypasses,
            "app role must be NOSUPERUSER NOBYPASSRLS"
        );

        let mut conn = pool.acquire().await?;
        let mut tx = conn.begin().await?;
        set_app_role(&mut tx).await?;
        for (table, sql) in [
            ("tasks", "SELECT COUNT(*) FROM tasks"),
            ("organizations", "SELECT COUNT(*) FROM organizations"),
            ("sessions", "SELECT COUNT(*) FROM sessions"),
        ] {
            let count: i64 = sqlx::query_scalar(sql).fetch_one(&mut *tx).await?;
            anyhow::ensure!(count == 0, "{table}: {count} rows leaked without GUC");
        }
        tx.rollback().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_rls_cross_tenant_read_is_denied_for_app_role() -> anyhow::Result<()> {
        let (state, config) = db_state().await?;
        let pool = (*state.db_pool).clone();
        ensure_app_role(&pool).await?;
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let task_a = seed_task(&state, &seed_a, "task A").await?;
        let task_b = seed_task(&state, &seed_b, "task B").await?;

        let mut tx = begin_tenant(&pool, seed_a.org_id).await?;
        set_app_role(tx.executor()).await?;
        let foreign_task: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = $1")
            .bind(task_b.id)
            .fetch_optional(tx.executor())
            .await?;
        anyhow::ensure!(foreign_task.is_none(), "tenant A read tenant B task");
        let own_task: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = $1")
            .bind(task_a.id)
            .fetch_optional(tx.executor())
            .await?;
        anyhow::ensure!(own_task == Some(task_a.id), "tenant A lost its own task");
        tx.rollback().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_rls_cross_tenant_write_is_rejected_by_with_check() -> anyhow::Result<()> {
        let (state, config) = db_state().await?;
        let pool = (*state.db_pool).clone();
        ensure_app_role(&pool).await?;
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;

        let mut tx = begin_tenant(&pool, seed_a.org_id).await?;
        set_app_role(tx.executor()).await?;
        let result = sqlx::query(
            "INSERT INTO tasks (id, workspace_id, organization_id, creator_id, title)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(Uuid::now_v7())
        .bind(seed_a.workspace_id)
        .bind(seed_b.org_id)
        .bind(seed_a.user_id)
        .bind("cross-tenant insert")
        .execute(tx.executor())
        .await;
        let Err(error) = result else {
            anyhow::bail!("cross-tenant insert was accepted");
        };
        // 42501 = insufficient_privilege, the SQLSTATE Postgres uses for an
        // RLS policy violation. The message is locale-dependent, so assert on
        // the code instead of the text.
        let rejected_by_rls = match &error {
            sqlx::Error::Database(db_error) => db_error.code().as_deref() == Some("42501"),
            _ => false,
        };
        anyhow::ensure!(rejected_by_rls, "unexpected rejection: {error}");
        tx.rollback().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_rls_guc_is_transaction_scoped_on_same_connection() -> anyhow::Result<()> {
        let (state, config) = db_state().await?;
        let pool = (*state.db_pool).clone();
        ensure_app_role(&pool).await?;
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let task_a = seed_task(&state, &seed_a, "scoped A").await?;
        let task_b = seed_task(&state, &seed_b, "scoped B").await?;

        let mut conn = pool.acquire().await?;
        {
            let mut tx = conn.begin().await?;
            let _ = sqlx::query("SELECT set_config('app.current_organization_id', $1, true)")
                .bind(seed_a.org_id.to_string())
                .execute(&mut *tx)
                .await?;
            set_app_role(&mut tx).await?;
            let seen: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = $1")
                .bind(task_a.id)
                .fetch_optional(&mut *tx)
                .await?;
            anyhow::ensure!(seen == Some(task_a.id), "A cannot see itself");
            tx.commit().await?;
        }
        {
            let mut tx = conn.begin().await?;
            let _ = sqlx::query("SELECT set_config('app.current_organization_id', $1, true)")
                .bind(seed_b.org_id.to_string())
                .execute(&mut *tx)
                .await?;
            set_app_role(&mut tx).await?;
            let leaked: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = $1")
                .bind(task_a.id)
                .fetch_optional(&mut *tx)
                .await?;
            anyhow::ensure!(leaked.is_none(), "GUC leaked from A into B's transaction");
            let own: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = $1")
                .bind(task_b.id)
                .fetch_optional(&mut *tx)
                .await?;
            anyhow::ensure!(own == Some(task_b.id), "B cannot see itself");
            tx.commit().await?;
        }

        // Production helper on a one-connection pool: after begin_tenant
        // commits, the next transaction on the same connection must see zero
        // rows. A session-scoped set_config(..., false) would leak the GUC and
        // make this fail; set_config(..., true) is transaction-local.
        let url = database_url()?;
        let single = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await?;
        {
            let mut tx = begin_tenant(&single, seed_a.org_id).await?;
            set_app_role(tx.executor()).await?;
            let seen: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = $1")
                .bind(task_a.id)
                .fetch_optional(tx.executor())
                .await?;
            anyhow::ensure!(
                seen == Some(task_a.id),
                "begin_tenant cannot see its own row"
            );
            tx.commit().await?;
        }
        {
            let mut tx = single.begin().await?;
            set_app_role(&mut tx).await?;
            let none: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = $1")
                .bind(task_a.id)
                .fetch_optional(&mut *tx)
                .await?;
            anyhow::ensure!(
                none.is_none(),
                "no-GUC transaction must see zero rows on the same connection"
            );
            tx.rollback().await?;
        }
        single.close().await;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_http_object_paths_never_leak_other_tenant() -> anyhow::Result<()> {
        let (state, config) = db_state().await?;
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let task_b = seed_task(&state, &seed_b, "B secret task").await?;

        let tasks = create_tasks_router().with_state(state.clone());
        let (status, body) =
            authed(tasks, &seed_a.token, "GET", &format!("/{}", task_b.id)).await?;
        anyhow::ensure!(
            !status.is_success(),
            "task B readable by A: {status} {body}"
        );
        anyhow::ensure!(
            !body.to_string().contains("B secret task"),
            "task B content leaked: {body}"
        );

        let workspaces = create_workspace_router().with_state(state.clone());
        let (status, body) = authed(
            workspaces,
            &seed_a.token,
            "GET",
            &format!("/{}", seed_b.workspace_id),
        )
        .await?;
        anyhow::ensure!(
            !status.is_success(),
            "workspace B readable by A: {status} {body}"
        );

        let orgs = create_org_router().with_state(state);
        let (status, body) =
            authed(orgs, &seed_a.token, "GET", &format!("/{}", seed_b.org_id)).await?;
        anyhow::ensure!(
            status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
            "org B path accepted for A: {status} {body}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_http_lists_never_include_other_tenant() -> anyhow::Result<()> {
        let (state, config) = db_state().await?;
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let task_a = seed_task(&state, &seed_a, "list A").await?;
        let task_b = seed_task(&state, &seed_b, "list B").await?;

        // A notification that belongs to tenant B but targets user A: only the
        // organization filter can keep it out of A's list.
        let notification_b = Notification::new(
            seed_b.org_id,
            seed_a.user_id,
            NotificationType::Assignment,
            task_b.id,
            None,
        );
        let _notification_b = PgNotificationRepository::new((*state.db_pool).clone())
            .create(notification_b)
            .await?
            .ok_or_else(|| anyhow::anyhow!("notification B not created"))?;

        let tasks = create_tasks_router().with_state(state.clone());
        let (status, body) = authed(tasks, &seed_a.token, "GET", "/").await?;
        anyhow::ensure!(status == StatusCode::OK, "tasks list {status}: {body}");
        anyhow::ensure!(
            !body.to_string().contains(&task_b.id.to_string()),
            "task B in A's list: {body}"
        );
        anyhow::ensure!(
            body.to_string().contains(&task_a.id.to_string()),
            "task A missing from own list: {body}"
        );

        let workspaces = create_workspace_router().with_state(state.clone());
        let (status, body) = authed(workspaces, &seed_a.token, "GET", "/").await?;
        anyhow::ensure!(status == StatusCode::OK, "workspaces list {status}: {body}");
        anyhow::ensure!(
            !body.to_string().contains(&seed_b.workspace_id.to_string()),
            "workspace B in A's list: {body}"
        );

        let orgs = create_org_router().with_state(state);
        let (status, body) = authed(orgs, &seed_a.token, "GET", "/").await?;
        anyhow::ensure!(status == StatusCode::OK, "orgs list {status}: {body}");
        anyhow::ensure!(
            !body.to_string().contains(&seed_b.org_id.to_string()),
            "org B in A's list: {body}"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires Postgres; set FLORA_DATABASE__POSTGRES_URL (cycle 167)"]
    async fn db_http_search_never_returns_other_tenant() -> anyhow::Result<()> {
        let (state, config) = db_state().await?;
        let seed_a = seed_member(&state, &config).await?;
        let seed_b = seed_member(&state, &config).await?;
        let marker = format!("xtenant{}", Uuid::now_v7().simple());
        let _task_b = seed_task(&state, &seed_b, &format!("B {marker}")).await?;

        let search = create_search_router().with_state(state.clone());
        let (status, body) = authed(
            search.clone(),
            &seed_b.token,
            "GET",
            &format!("/?q={marker}"),
        )
        .await?;
        anyhow::ensure!(status == StatusCode::OK, "B search {status}: {body}");
        anyhow::ensure!(
            body["results"]
                .as_array()
                .is_some_and(|results| !results.is_empty()),
            "marker not searchable for its own tenant: {body}"
        );

        let (status, body) = authed(search, &seed_a.token, "GET", &format!("/?q={marker}")).await?;
        anyhow::ensure!(status == StatusCode::OK, "A search {status}: {body}");
        anyhow::ensure!(
            body["results"].as_array().is_none_or(Vec::is_empty),
            "tenant B result returned to A: {body}"
        );
        Ok(())
    }
}
