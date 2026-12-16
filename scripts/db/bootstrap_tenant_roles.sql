-- Bootstrap of the PostgreSQL roles used by the tenant-isolation rollout.
--
-- Run ONCE as a superuser (or a role with CREATEROLE), outside the sqlx
-- migrations, exactly as ADR-0004 requires: migrations run through the pool
-- role and must not own role provisioning.
--
-- The application password is never versioned. Pass it from the vault:
--
--   psql -v app_password="$FLORA_APP_PASSWORD" \
--        -f scripts/db/bootstrap_tenant_roles.sql
--
-- ADR-0006 step 2 (implemented in spec 214) separates migrations from the
-- app pool. Activation procedure, per environment, as a superuser:
--   1. Apply all migrations with the privileged (superuser) URL.
--   2. Run this bootstrap once (roles, ownership transfer, grants, secdef).
--   3. Point the app pool at flora_app (DATABASE_URL) and set
--      FLORA_DATABASE__MIGRATION_URL to the privileged URL: startup then
--      migrates via that pool (closed right after), probes that all 14
--      secdef functions are owned by flora_secdef, and fails closed
--      otherwise. A non-bypass pool without MIGRATION_URL never starts.
--   4. Canary the authenticated flows (login, select-organization, channels,
--      files) before promoting staging -> production.
-- Rollback: restore DATABASE_URL to the superuser URL and unset
-- FLORA_DATABASE__MIGRATION_URL; no data migration is involved.
-- Until step 3 is executed, the runtime pool remains superuser/BYPASSRLS
-- and the application-level tenant filter stays the primary isolation.

\set ON_ERROR_STOP on

\if :{?app_password}
\else
  \echo 'app_password is required: psql -v app_password="$FLORA_APP_PASSWORD" -f scripts/db/bootstrap_tenant_roles.sql'
  DO $$ BEGIN RAISE EXCEPTION 'app_password is required'; END $$;
\endif

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_owner') THEN
        CREATE ROLE flora_owner NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_app') THEN
        CREATE ROLE flora_app LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS;
    END IF;
END $$;

-- Least privilege: the app never owns tables and can never bypass RLS.
ALTER ROLE flora_app NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE;
ALTER ROLE flora_owner NOLOGIN NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE;

ALTER ROLE flora_app PASSWORD :'app_password';

-- ADR-0004: flora_owner owns the schema objects and runs DDL/migrations; it is
-- NOLOGIN and is never used by a connection pool. The superuser performs the
-- ownership transfer (SET ROLE as the pool role fails on _sqlx_migrations).
DO $$
DECLARE
    target RECORD;
BEGIN
    FOR target IN
        SELECT tablename FROM pg_tables WHERE schemaname = 'public'
    LOOP
        EXECUTE format('ALTER TABLE public.%I OWNER TO flora_owner', target.tablename);
    END LOOP;
END $$;

GRANT USAGE ON SCHEMA public TO flora_app;
-- flora_owner runs DDL/migrations, so it needs CREATE on the schema.
GRANT CREATE ON SCHEMA public TO flora_owner;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO flora_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO flora_app;

-- The app role must not write migration bookkeeping, even though it receives
-- DML on all tables above.
DO $$
BEGIN
    IF to_regclass('public.schema_migrations') IS NOT NULL THEN
        EXECUTE 'REVOKE ALL ON TABLE public.schema_migrations FROM flora_app';
    END IF;
    IF to_regclass('public._sqlx_migrations') IS NOT NULL THEN
        EXECUTE 'REVOKE ALL ON TABLE public._sqlx_migrations FROM flora_app';
    END IF;
END $$;

-- Future tables inherit the same app grants whether they are created by the
-- current migration role (superuser today) or by flora_owner.
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO flora_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT USAGE, SELECT ON SEQUENCES TO flora_app;
ALTER DEFAULT PRIVILEGES FOR ROLE flora_owner IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO flora_app;
ALTER DEFAULT PRIVILEGES FOR ROLE flora_owner IN SCHEMA public
    GRANT USAGE, SELECT ON SEQUENCES TO flora_app;

-- SECURITY DEFINER pre-tenant lookups (spec 213, ADR-0006 preparation).
-- flora_secdef is a dedicated BYPASSRLS definer owner: flora_owner is
-- NOBYPASSRLS and FORCE ROW LEVEL SECURITY applies to table owners, so
-- definer functions owned by flora_owner would still see zero rows without
-- a tenant GUC. This section is authoritative and idempotent; the guarded
-- block in migration 20261212000001 applies the same transfer whenever the
-- roles already exist. Either run order converges.
DO $$
DECLARE
    fn RECORD;
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_secdef') THEN
        CREATE ROLE flora_secdef NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE BYPASSRLS;
    END IF;
    ALTER ROLE flora_secdef NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE BYPASSRLS;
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
              'flora_lookup_org_by_idp',
              'flora_revoke_session_by_id',
              'flora_revoke_sessions_for_user_except',
              'flora_lookup_user_by_id_for_password_auth',
              'flora_replace_password_hash',
              'flora_count_non_system_organizations',
              'flora_replace_password_hash_unconditional',
              'flora_bootstrap_first_tenant',
              'flora_bind_oidc_subject',
              'flora_insert_user'
          )
    LOOP
        EXECUTE format('ALTER FUNCTION %s OWNER TO flora_secdef', fn.sig);
        EXECUTE format('REVOKE ALL ON FUNCTION %s FROM PUBLIC', fn.sig);
        EXECUTE format('GRANT EXECUTE ON FUNCTION %s TO flora_app', fn.sig);
    END LOOP;
    -- The definer role also needs SELECT on the underlying tables (table
    -- privileges are checked against the function owner). Tables always
    -- appear together via the init migration, so one guard suffices; on a
    -- bootstrap-before-migrations run this block no-ops and the migration's
    -- guarded block applies the grants once the role exists.
    IF to_regclass('public.sessions') IS NOT NULL THEN
        GRANT SELECT ON public.sessions, public.users, public.memberships, public.organizations TO flora_secdef;
        GRANT UPDATE ON public.sessions TO flora_secdef;
        GRANT UPDATE ON public.users TO flora_secdef;
        -- Bootstrap surface (spec 221): first-tenant creation inserts.
        GRANT INSERT ON public.organizations, public.users, public.roles,
            public.memberships, public.workspaces, public.sessions TO flora_secdef;
        GRANT SELECT ON public.roles, public.workspaces TO flora_secdef;
    END IF;
END $$;
