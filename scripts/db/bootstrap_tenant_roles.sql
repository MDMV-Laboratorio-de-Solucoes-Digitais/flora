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
-- Do NOT point the API pool at flora_app while startup still runs sqlx
-- migrations through that pool: flora_app owns nothing and cannot write
-- _sqlx_migrations (both revoked below). Migrations must run as the migration
-- role (superuser today, or flora_owner via SET ROLE) until ADR-0006 step 2
-- separates startup migrations from the app pool. The app-pool switch is a
-- deployment/credential step (Tier 4, ADR-0006), not part of this script.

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
