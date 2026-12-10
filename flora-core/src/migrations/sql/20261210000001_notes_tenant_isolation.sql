-- 167 follow-up: notes was created after the tenant-isolation migration
-- (20261207000003), so its FORCE RLS and tenant policies live in this later
-- migration. Same contract as the other tenant tables: a RESTRICTIVE policy
-- keyed on the transaction-local GUC, plus a permissive base so the restrictive
-- policy is not a default-deny for the app role.

ALTER TABLE notes ENABLE ROW LEVEL SECURITY;
ALTER TABLE notes FORCE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS flora_authenticated_access ON notes;
DROP POLICY IF EXISTS flora_tenant_isolation ON notes;

CREATE POLICY flora_authenticated_access ON notes
    AS PERMISSIVE FOR ALL TO PUBLIC
    USING (true) WITH CHECK (true);

CREATE POLICY flora_tenant_isolation ON notes
    AS RESTRICTIVE FOR ALL TO PUBLIC
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid)
    WITH CHECK (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid);
