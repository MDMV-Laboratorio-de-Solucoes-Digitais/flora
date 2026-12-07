-- Direct messages now produce in-app notifications.
-- The original CHECK was unnamed, so PostgreSQL named it
-- notifications_event_type_check. Recreate it with the same types plus
-- DirectMessage; no data backfill is needed.

-- The original CHECK was unnamed, so its name is whatever PostgreSQL
-- generated (normally notifications_event_type_check). Find it by definition
-- instead of assuming the name, so the migration cannot silently no-op.
DO $$
DECLARE
    constraint_name text;
BEGIN
    SELECT conname INTO constraint_name
    FROM pg_constraint
    WHERE conrelid = 'notifications'::regclass
      AND contype = 'c'
      AND pg_get_constraintdef(oid) LIKE '%event_type%';
    IF constraint_name IS NOT NULL THEN
        EXECUTE format('ALTER TABLE notifications DROP CONSTRAINT %I', constraint_name);
    END IF;
END $$;

ALTER TABLE notifications
    ADD CONSTRAINT notifications_event_type_check CHECK (event_type IN (
        'Mention', 'Assignment', 'Reply', 'FileShare', 'ContentUpdate',
        'TaskCompleted', 'Invitation', 'RoleChange', 'WorkspaceActivity',
        'DirectMessage'
    ));
