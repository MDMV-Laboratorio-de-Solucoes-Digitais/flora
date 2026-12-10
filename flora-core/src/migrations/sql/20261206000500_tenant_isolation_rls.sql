-- 167: multi-tenant isolation.
--
-- 1. Maps the external IdP organization to the Flora tenant without using the
--    external id as the primary key (vendor independence, ADR-0005).
-- 2. Turns the RLS that was enabled-but-inert into enforceable policies:
--    FORCE ROW LEVEL SECURITY, RESTRICTIVE tenant policy, transaction-local GUC.
--
-- The tenant GUC is only ever written by flora-core::rls (set_config(..., true)
-- as the first statement of an explicit transaction). A missing, empty or
-- foreign GUC yields NULL and therefore zero rows: fail-closed, never "see all".
--
-- Rollout note (ADR-0006): the runtime connection remains the owner/superuser
-- until the application pool is switched to the NOBYPASSRLS flora_app role.
-- That switch is a credential/deployment change and is NOT part of this
-- migration. Before that switch, the authentication path (session lookup by
-- jti, user lookup, organization lookup) must move behind a SECURITY DEFINER
-- session function (ADR-0005 ressalva): those lookups happen before a tenant is
-- known, and FORCE would otherwise deny them for the app role.

-- Fail closed if the migration role is subject to FORCE RLS. Superusers and
-- BYPASSRLS roles bypass it; a table owner without those attributes would see
-- zero rows after FORCE and break authentication. The ADR-0006 role switch must
-- land before this migration is ever run by a NOBYPASSRLS role.
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_roles
        WHERE rolname = current_user AND (rolsuper OR rolbypassrls)
    ) THEN
        RAISE EXCEPTION
            'tenant isolation requires a superuser or BYPASSRLS migration role; current role % would be subject to FORCE RLS',
            current_user;
    END IF;
END $$;

ALTER TABLE organizations
    ADD COLUMN IF NOT EXISTS idp_org_id VARCHAR(255);

CREATE UNIQUE INDEX IF NOT EXISTS uk_organizations_idp_org_id
    ON organizations (idp_org_id)
    WHERE idp_org_id IS NOT NULL;

-- Tables carrying organization_id directly. organizations/users are handled
-- separately below because their tenant key is the row id / membership.
DO $$
DECLARE
    target RECORD;
    tenant_predicate TEXT;
BEGIN
    FOR target IN
        SELECT *
        FROM (VALUES
            ('memberships'),
            ('roles'),
            ('workspaces'),
            ('channels'),
            ('messages'),
            ('tasks'),
            ('files'),
            ('notifications'),
            ('sessions'),
            ('dm_conversations'),
            ('dm_messages')
        ) AS tables(table_name)
    LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', target.table_name);
        EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY', target.table_name);
        EXECUTE format('DROP POLICY IF EXISTS flora_authenticated_access ON %I', target.table_name);
        EXECUTE format('DROP POLICY IF EXISTS flora_tenant_isolation ON %I', target.table_name);

        -- A RESTRICTIVE policy alone is not enough: restrictive policies are
        -- ANDed with permissive ones, and with none present PostgreSQL denies
        -- everything. The permissive base grants nothing beyond the tenant
        -- policy that follows.
        EXECUTE format(
            'CREATE POLICY flora_authenticated_access ON %I
               AS PERMISSIVE FOR ALL TO PUBLIC
               USING (true) WITH CHECK (true)',
            target.table_name
        );

        tenant_predicate :=
            'organization_id = NULLIF(current_setting(''app.current_organization_id'', true), '''')::uuid';
        EXECUTE format(
            'CREATE POLICY flora_tenant_isolation ON %I
               AS RESTRICTIVE FOR ALL TO PUBLIC
               USING (%s) WITH CHECK (%s)',
            target.table_name, tenant_predicate, tenant_predicate
        );
    END LOOP;
END $$;

-- Tenant root: a row is visible only when it is the organization bound to the
-- current transaction.
ALTER TABLE organizations ENABLE ROW LEVEL SECURITY;
ALTER TABLE organizations FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS flora_authenticated_access ON organizations;
DROP POLICY IF EXISTS flora_tenant_isolation ON organizations;
CREATE POLICY flora_authenticated_access ON organizations
    AS PERMISSIVE FOR ALL TO PUBLIC
    USING (true) WITH CHECK (true);
CREATE POLICY flora_tenant_isolation ON organizations
    AS RESTRICTIVE FOR ALL TO PUBLIC
    USING (id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid)
    WITH CHECK (id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid);

-- users has no organization_id: tenancy is expressed through memberships.
ALTER TABLE users ENABLE ROW LEVEL SECURITY;
ALTER TABLE users FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS flora_authenticated_access ON users;
DROP POLICY IF EXISTS flora_tenant_isolation ON users;
CREATE POLICY flora_authenticated_access ON users
    AS PERMISSIVE FOR ALL TO PUBLIC
    USING (true) WITH CHECK (true);
CREATE POLICY flora_tenant_isolation ON users
    AS RESTRICTIVE FOR ALL TO PUBLIC
    USING (
        EXISTS (
            SELECT 1
            FROM memberships m
            WHERE m.user_id = users.id
              AND m.organization_id =
                  NULLIF(current_setting('app.current_organization_id', true), '')::uuid
        )
    )
    WITH CHECK (
        EXISTS (
            SELECT 1
            FROM memberships m
            WHERE m.user_id = users.id
              AND m.organization_id =
                  NULLIF(current_setting('app.current_organization_id', true), '')::uuid
        )
    );
