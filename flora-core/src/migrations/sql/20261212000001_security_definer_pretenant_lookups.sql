-- 213: SECURITY DEFINER preparation for the ADR-0006 runtime flip.
--
-- Before a tenant GUC exists, the app must look up the session (by jti),
-- the user (by subject/email), memberships and the IdP-mapped organization.
-- Under FORCE RLS with the NOBYPASSRLS flora_app role and no GUC, plain
-- table reads return zero rows, so those pool lookups move behind definer
-- functions owned by the dedicated BYPASSRLS role flora_secdef (flora_owner
-- is NOBYPASSRLS and FORCE applies to owners, so definer functions owned by
-- flora_owner would still see zero rows).
--
-- Ordering: this migration opportunistically creates the definer role and
-- transfers ownership/grants inside guarded blocks (WARNING on insufficient
-- privilege, never fails the deploy). scripts/db/bootstrap_tenant_roles.sql
-- is the authoritative counterpart (run by the SE as superuser): it ensures
-- the role and re-applies owner/grants. Either run order converges. The
-- migration is one-shot under sqlx tracking; manual replay needs a
-- superuser (or the bootstrap path) once ownership has moved.
--
-- Hardening notes:
-- - search_path is pinned to pg_catalog, public, pg_temp: pg_temp is listed
--   LAST on purpose (an unlisted pg_temp is searched FIRST, letting a caller
--   shadow tables with temp tables under definer privileges).
-- - Bodies are schema-qualified and lists are explicit in physical column
--   order (ALTERs append columns at the end); a future column addition will
--   fail the next CREATE OR REPLACE loudly instead of silently widening the
--   definer surface.
-- - Email arguments are matched exactly; callers lowercase (repositories do).
--
-- Scope boundary (prep only, NOT the flip): writes (create user/session,
-- revoke, assign_role), find_by_id and the wildcard-admin queries still run
-- as table reads/writes and remain blockers for the credential flip, which
-- stays a Tier-4 SE action. The runtime pool is unchanged by this migration.

CREATE OR REPLACE FUNCTION flora_lookup_session_by_jti(p_jti text)
RETURNS SETOF sessions
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT id, user_id, organization_id, jti, refresh_token_id, client_ip,
           user_agent, expires_at, last_activity_at, is_active, created_at,
           updated_at, id_token_hint
    FROM public.sessions
    WHERE jti = p_jti;
$$;

CREATE OR REPLACE FUNCTION flora_lookup_user_by_oidc_subject(p_oidc_subject text)
RETURNS TABLE (
    id uuid, email text, oidc_subject text, password_hash text,
    password_updated_at timestamptz, must_change_password boolean,
    display_name text, avatar_url text, profile jsonb, is_active boolean,
    created_at timestamptz, updated_at timestamptz
)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT id, email, oidc_subject, NULL::text, password_updated_at,
           must_change_password, display_name, avatar_url, profile, is_active,
           created_at, updated_at
    FROM public.users
    WHERE oidc_subject = p_oidc_subject;
$$;

CREATE OR REPLACE FUNCTION flora_lookup_user_by_email(p_email text)
RETURNS TABLE (
    id uuid, email text, oidc_subject text, password_hash text,
    password_updated_at timestamptz, must_change_password boolean,
    display_name text, avatar_url text, profile jsonb, is_active boolean,
    created_at timestamptz, updated_at timestamptz
)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT id, email, oidc_subject, NULL::text, password_updated_at,
           must_change_password, display_name, avatar_url, profile, is_active,
           created_at, updated_at
    FROM public.users
    WHERE email = p_email;
$$;

CREATE OR REPLACE FUNCTION flora_lookup_user_for_password_auth(p_email text)
RETURNS SETOF users
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT id, email, oidc_subject, display_name, avatar_url, profile, is_active,
           created_at, updated_at, password_hash, password_updated_at,
           must_change_password
    FROM public.users
    WHERE email = p_email;
$$;

CREATE OR REPLACE FUNCTION flora_lookup_membership(p_user_id uuid, p_organization_id uuid)
RETURNS SETOF memberships
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT user_id, organization_id, role_id, joined_at, metadata
    FROM public.memberships
    WHERE user_id = p_user_id AND organization_id = p_organization_id;
$$;

CREATE OR REPLACE FUNCTION flora_lookup_memberships_by_user(p_user_id uuid)
RETURNS SETOF memberships
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT user_id, organization_id, role_id, joined_at, metadata
    FROM public.memberships
    WHERE user_id = p_user_id;
$$;

CREATE OR REPLACE FUNCTION flora_lookup_org_by_idp(p_idp_org_id text)
RETURNS SETOF organizations
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT id, name, slug, settings, created_at, updated_at, idp_org_id
    FROM public.organizations
    WHERE idp_org_id = p_idp_org_id;
$$;

REVOKE ALL ON FUNCTION flora_lookup_session_by_jti(text) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_lookup_user_by_oidc_subject(text) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_lookup_user_by_email(text) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_lookup_user_for_password_auth(text) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_lookup_membership(uuid, uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_lookup_memberships_by_user(uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_lookup_org_by_idp(text) FROM PUBLIC;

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
        RAISE WARNING 'secdef prep: flora_secdef creation deferred to scripts/db/bootstrap_tenant_roles.sql';
    END;
    IF can_prepare THEN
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
                EXECUTE format('ALTER FUNCTION %s OWNER TO flora_secdef', fn.sig);
                IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_app') THEN
                    EXECUTE format('GRANT EXECUTE ON FUNCTION %s TO flora_app', fn.sig);
                END IF;
            END LOOP;
            -- The definer role also needs SELECT on the underlying tables:
            -- SECURITY DEFINER checks table privileges against the function
            -- owner, not the caller.
            GRANT SELECT ON public.sessions, public.users, public.memberships, public.organizations TO flora_secdef;
        EXCEPTION WHEN insufficient_privilege THEN
            RAISE WARNING 'secdef prep: ownership/grants deferred to scripts/db/bootstrap_tenant_roles.sql';
        END;
    END IF;
END $$;
