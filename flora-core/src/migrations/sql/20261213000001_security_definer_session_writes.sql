-- 214 adendo: SECURITY DEFINER session revocation writes (ADR-0006 step 2).
--
-- The spec-213 migration moved pre-tenant *lookups* behind definer functions
-- and explicitly left writes as blockers for the credential flip: under
-- FORCE RLS, pool-direct UPDATEs on `sessions` without a tenant GUC see zero
-- rows. Revocation by id and revoke-all-except-current are pre-tenant in
-- nature (the caller's session org is only known after the secdef lookup),
-- so they move behind definer functions owned by flora_secdef, following the
-- exact guarded pattern of 20261212000001: REVOKE ALL FROM PUBLIC, ownership
-- transfer + EXECUTE grant best-effort with WARNING, authoritative
-- counterpart in scripts/db/bootstrap_tenant_roles.sql. Either run order
-- converges; the definer role needs UPDATE on sessions (checked against the
-- function owner).
--
-- Session *creation* deliberately does NOT get a definer function: callers
-- go through TenantTx bound to the session's own organization (the nil
-- preselection org included), which the tenant policy already admits.

CREATE OR REPLACE FUNCTION flora_revoke_session_by_id(p_session_id uuid)
RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    WITH revoked AS (
        UPDATE public.sessions SET is_active = false
        WHERE id = p_session_id
        RETURNING id
    )
    SELECT EXISTS (SELECT 1 FROM revoked);
$$;

CREATE OR REPLACE FUNCTION flora_revoke_sessions_for_user_except(p_user_id uuid, p_except_jti text)
RETURNS bigint
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    WITH revoked AS (
        UPDATE public.sessions SET is_active = false
        WHERE user_id = p_user_id AND jti <> p_except_jti AND is_active = true
        RETURNING id
    )
    SELECT count(*) FROM revoked;
$$;

-- Password-change path (found by the spec-214 rehearsal): the handler runs
-- before/without a tenant GUC (forced-change users arrive on a nil-org
-- session), so its user lookup and hash CAS cannot go through pool-direct
-- table access under FORCE RLS.
CREATE OR REPLACE FUNCTION flora_lookup_user_by_id_for_password_auth(p_user_id uuid)
RETURNS SETOF users
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT id, email, oidc_subject, display_name, avatar_url, profile, is_active,
           created_at, updated_at, password_hash, password_updated_at,
           must_change_password
    FROM public.users
    WHERE id = p_user_id;
$$;

CREATE OR REPLACE FUNCTION flora_replace_password_hash(p_user_id uuid, p_expected_hash text, p_new_hash text, p_updated_at timestamptz)
RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    WITH updated AS (
        UPDATE public.users
        SET password_hash = p_new_hash, password_updated_at = p_updated_at,
            must_change_password = false
        WHERE id = p_user_id AND password_hash = p_expected_hash
        RETURNING id
    )
    SELECT EXISTS (SELECT 1 FROM updated);
$$;

REVOKE ALL ON FUNCTION flora_revoke_session_by_id(uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_revoke_sessions_for_user_except(uuid, text) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_lookup_user_by_id_for_password_auth(uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_replace_password_hash(uuid, text, text, timestamptz) FROM PUBLIC;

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
        RAISE WARNING 'secdef session writes: flora_secdef creation deferred to scripts/db/bootstrap_tenant_roles.sql';
    END;
    IF can_prepare THEN
        BEGIN
            FOR fn IN
                SELECT p.oid::regprocedure AS sig
                FROM pg_proc p
                JOIN pg_namespace n ON n.oid = p.pronamespace
                WHERE n.nspname = 'public'
                  AND p.proname IN (
                      'flora_revoke_session_by_id',
                      'flora_revoke_sessions_for_user_except',
                      'flora_lookup_user_by_id_for_password_auth',
                      'flora_replace_password_hash'
                  )
            LOOP
                EXECUTE format('ALTER FUNCTION %s OWNER TO flora_secdef', fn.sig);
                IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_app') THEN
                    EXECUTE format('GRANT EXECUTE ON FUNCTION %s TO flora_app', fn.sig);
                END IF;
            END LOOP;
            GRANT UPDATE ON public.sessions, public.users TO flora_secdef;
        EXCEPTION WHEN insufficient_privilege THEN
            RAISE WARNING 'secdef session writes: ownership/grants deferred to scripts/db/bootstrap_tenant_roles.sql';
        END;
    END IF;
END $$;
