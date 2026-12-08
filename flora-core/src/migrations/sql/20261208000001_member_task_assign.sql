-- Cycle 178: backfill `task:assign` on builtin Member roles created before
-- the assignment-permission enforcement. Runtime-created orgs store the
-- canonical name; seed-created orgs store the legacy alias — grant both so
-- `Role::has_permission` matches either dialect. Builtin roles cannot be
-- edited through the RBAC API, so a data migration is the only safe path.
UPDATE roles
SET permissions = permissions || '["task:assign", "TaskAssign"]'::jsonb
WHERE name = 'Member'
  AND is_builtin
  AND NOT (permissions @> '["task:assign"]'::jsonb)
  AND NOT (permissions @> '["TaskAssign"]'::jsonb);
