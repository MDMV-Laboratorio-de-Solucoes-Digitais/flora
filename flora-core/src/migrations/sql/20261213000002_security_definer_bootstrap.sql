-- 221: SECURITY DEFINER bootstrap surface (ADR-0006 step 2 preparation).
--
-- The one-time installation bootstrap, its status count, and the startup
-- administrator-password recovery are pre-tenant by nature: they run before
-- any organization exists. Under FORCE RLS the pool-direct statements they
-- used fail — organizations requires id = GUC, users requires an existing
-- membership in the GUC organization (circular: the membership cannot exist
-- before the user), and the startup UPDATE sees zero rows without a GUC.
-- Following the exact guarded pattern of 20261212000001/20261213000001, the
-- three operations move behind definer functions owned by flora_secdef:
-- first-tenant creation (advisory lock + guard + all inserts, atomic),
-- the non-system organization count, and the unconditional password-hash
-- replacement used by startup recovery (the CAS variant from 214 requires
-- the current hash, which the no-secret pre-tenant lookup never returns).
-- Either run order converges with scripts/db/bootstrap_tenant_roles.sql.

CREATE OR REPLACE FUNCTION flora_count_non_system_organizations()
RETURNS bigint
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT count(*)
    FROM public.organizations
    WHERE id <> '00000000-0000-0000-0000-000000000000';
$$;

CREATE OR REPLACE FUNCTION flora_replace_password_hash_unconditional(p_user_id uuid, p_new_hash text, p_updated_at timestamptz)
RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
    WITH updated AS (
        UPDATE public.users
        SET password_hash = p_new_hash, password_updated_at = p_updated_at
        WHERE id = p_user_id
        RETURNING id
    )
    SELECT EXISTS (SELECT 1 FROM updated);
$$;

CREATE OR REPLACE FUNCTION flora_bootstrap_first_tenant(
    p_lock_key bigint,
    p_now timestamptz,
    p_org_id uuid,
    p_org_name text,
    p_org_slug text,
    p_org_settings jsonb,
    p_user_id uuid,
    p_email text,
    p_oidc_subject text,
    p_password_hash text,
    p_display_name text,
    p_avatar_url text,
    p_profile jsonb,
    p_is_active boolean,
    p_role_id uuid,
    p_role_name text,
    p_role_permissions jsonb,
    p_role_description text,
    p_role_is_builtin boolean,
    p_membership_metadata jsonb,
    p_workspace_id uuid,
    p_workspace_name text,
    p_workspace_description text,
    p_session_id uuid,
    p_jti text,
    p_session_expires_at timestamptz,
    p_client_ip text,
    p_user_agent text
)
RETURNS TABLE(created boolean, organization_id uuid, user_id uuid, workspace_id uuid)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
AS $$
BEGIN
    PERFORM pg_advisory_xact_lock(p_lock_key);
    IF EXISTS (
        SELECT 1 FROM public.organizations
        WHERE id <> '00000000-0000-0000-0000-000000000000'
    ) THEN
        RETURN QUERY SELECT false, NULL::uuid, NULL::uuid, NULL::uuid;
        RETURN;
    END IF;

    INSERT INTO public.organizations (id, name, slug, settings, idp_org_id, created_at, updated_at)
    VALUES (p_org_id, p_org_name, p_org_slug, p_org_settings, NULL, p_now, p_now);

    INSERT INTO public.users (id, email, oidc_subject, password_hash, password_updated_at,
                              display_name, avatar_url, profile, is_active, created_at, updated_at)
    VALUES (p_user_id, p_email, p_oidc_subject, p_password_hash, p_now,
            p_display_name, p_avatar_url, p_profile, p_is_active, p_now, p_now);

    INSERT INTO public.roles (id, organization_id, name, permissions, description,
                              is_builtin, created_at, updated_at)
    VALUES (p_role_id, p_org_id, p_role_name, p_role_permissions, p_role_description,
            p_role_is_builtin, p_now, p_now);

    INSERT INTO public.memberships (user_id, organization_id, role_id, joined_at, metadata)
    VALUES (p_user_id, p_org_id, p_role_id, p_now, p_membership_metadata);

    INSERT INTO public.workspaces (id, organization_id, name, description, created_at, updated_at)
    VALUES (p_workspace_id, p_org_id, p_workspace_name, p_workspace_description, p_now, p_now);

    INSERT INTO public.sessions (id, user_id, organization_id, jti, refresh_token_id,
                                 client_ip, user_agent, expires_at, last_activity_at,
                                 is_active, created_at, updated_at)
    VALUES (p_session_id, p_user_id, p_org_id, p_jti, NULL,
            p_client_ip, p_user_agent, p_session_expires_at, p_now,
            true, p_now, p_now);

    RETURN QUERY SELECT true, p_org_id, p_user_id, p_workspace_id;
END;
$$;

REVOKE ALL ON FUNCTION flora_count_non_system_organizations() FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_replace_password_hash_unconditional(uuid, text, timestamptz) FROM PUBLIC;
REVOKE ALL ON FUNCTION flora_bootstrap_first_tenant(bigint, timestamptz, uuid, text, text, jsonb, uuid, text, text, text, text, text, jsonb, boolean, uuid, text, jsonb, text, boolean, jsonb, uuid, text, text, uuid, text, timestamptz, text, text) FROM PUBLIC;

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
        RAISE WARNING 'secdef bootstrap: flora_secdef creation deferred to scripts/db/bootstrap_tenant_roles.sql';
    END;
    IF can_prepare THEN
        BEGIN
            FOR fn IN
                SELECT p.oid::regprocedure AS sig
                FROM pg_proc p
                JOIN pg_namespace n ON n.oid = p.pronamespace
                WHERE n.nspname = 'public'
                  AND p.proname IN (
                      'flora_count_non_system_organizations',
                      'flora_replace_password_hash_unconditional',
                      'flora_bootstrap_first_tenant'
                  )
            LOOP
                EXECUTE format('ALTER FUNCTION %s OWNER TO flora_secdef', fn.sig);
                IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'flora_app') THEN
                    EXECUTE format('GRANT EXECUTE ON FUNCTION %s TO flora_app', fn.sig);
                END IF;
            END LOOP;
            GRANT INSERT ON public.organizations, public.users, public.roles,
                public.memberships, public.workspaces, public.sessions TO flora_secdef;
            GRANT SELECT ON public.roles, public.workspaces TO flora_secdef;
        EXCEPTION WHEN insufficient_privilege THEN
            RAISE WARNING 'secdef bootstrap: ownership/grants deferred to scripts/db/bootstrap_tenant_roles.sql';
        END;
    END IF;
END $$;
