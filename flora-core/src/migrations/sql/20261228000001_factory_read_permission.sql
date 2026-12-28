-- 230: grant the granular `factory:read` permission to existing builtin Admin
-- roles created before the permission existed. Admins keep access when the
-- factory-jobs proxy stops accepting broad `org:admin` as a substitute.
-- Idempotent; runs under the privileged migration role (same pattern as 178).
UPDATE roles
SET permissions = permissions || '["factory:read"]'::jsonb,
    updated_at = NOW()
WHERE is_builtin = TRUE
  AND name = 'Admin'
  AND jsonb_typeof(permissions) = 'array'
  AND NOT (permissions ? 'factory:read')
  AND NOT (permissions ? 'FactoryRead');
