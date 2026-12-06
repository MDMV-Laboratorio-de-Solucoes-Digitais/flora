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
-- After running this, point the API pool at flora_app. That connection-string
-- change is a deployment/credential step (Tier 4, ADR-0006), not part of this
-- script.

\set ON_ERROR_STOP on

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

GRANT USAGE ON SCHEMA public TO flora_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO flora_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO flora_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO flora_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT USAGE, SELECT ON SEQUENCES TO flora_app;
