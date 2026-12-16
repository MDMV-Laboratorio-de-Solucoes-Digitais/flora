-- OIDC JIT user writes behind SECURITY DEFINER (ADR-0006 step 2 follow-up).
--
-- The spec-213/214 migrations moved pre-tenant lookups and session/hash
-- writes behind definer functions, but OIDC user resolution was left on
-- pool-direct table access. Under FORCE RLS with the flora_app pool that
-- breaks in staging (proven live 2026-12-15): the membership-based
-- restrictive policy on `users` sees zero rows for a pre-membership
-- identity, so the CAS bind updates nothing and the INSERT for a new
-- OIDC user violates WITH CHECK (no membership exists yet by design).
-- Both writes are pre-tenant in nature, so they move behind definer
-- functions owned by flora_secdef, following the exact guarded pattern
-- of 20261213000001: REVOKE ALL FROM PUBLIC, ownership transfer +
-- EXECUTE grant best-effort with WARNING, authoritative counterpart in
-- scripts/db/bootstrap_tenant_roles.sql.

CREATE OR REPLACE FUNCTION flora_bind_oidc_subject(p_user_id uuid, p_subject text, p_updated_at timestamptz)
RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    WITH updated AS (
        UPDATE public.users
        SET oidc_subject = p_subject, updated_at = p_updated_at
        WHERE id = p_user_id AND oidc_subject IS NULL AND is_active = true
        RETURNING id
    )
    SELECT EXISTS (SELECT 1 FROM updated);
$$;

CREATE OR REPLACE FUNCTION flora_insert_user(p_id uuid, p_email text, p_oidc_subject text, p_password_hash text, p_password_updated_at timestamptz, p_must_change_password boolean, p_display_name text, p_avatar_url text, p_profile jsonb, p_is_active boolean)
RETURNS SETOF public.users
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    INSERT INTO public.users (id, email, oidc_subject, password_hash, password_updated_at, must_change_password, display_name, avatar_url, profile, is_active)
    VALUES (p_id, p_email, p_oidc_subject, p_password_hash, p_password_updated_at, p_must_change_password, p_display_name, p_avatar_url, p_profile, p_is_active)
    RETURNING *;
$$;

REVOKE ALL ON FUNCTION flora_bind_oidc_subject(uuid, text, timestamptz) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_insert_user(uuid, text, text, text, timestamptz, boolean, text, text, jsonb, boolean) FROM PUBLIC;

DO $$
DECLARE
    fn RECORD;
    can_prepare boolean := true;
BEGIN
    BEGIN
        IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_secdef') THEN
            CREATE ROLE flora_secdef NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE BYPASSRLS;
        END IF;
    EXCEPTION WHEN insufficient_privilege THEN
        can_prepare := false;
        RAISE WARNING 'secdef oidc user writes: flora_secdef creation deferred to scripts/db/bootstrap_tenant_roles.sql';
    END;
    IF can_prepare THEN
        BEGIN
            FOR fn IN
                SELECT p.oid::regprocedure AS sig
                FROM pg_proc p
                JOIN pg_namespace n ON n.oid = p.pronamespace
                WHERE n.nspname = 'public'
                  AND p.proname IN (
                      'flora_bind_oidc_subject',
                      'flora_insert_user'
                  )
            LOOP
                EXECUTE format('ALTER FUNCTION %s OWNER TO flora_secdef', fn.sig);
                IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_app') THEN
                    EXECUTE format('GRANT EXECUTE ON FUNCTION %s TO flora_app', fn.sig);
                END IF;
            END LOOP;
            GRANT INSERT, UPDATE ON public.users TO flora_secdef;
        EXCEPTION WHEN insufficient_privilege THEN
            RAISE WARNING 'secdef oidc user writes: ownership/grants deferred to scripts/db/bootstrap_tenant_roles.sql';
        END;
    END IF;
END $$;
