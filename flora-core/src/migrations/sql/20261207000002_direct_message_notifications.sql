-- Direct messages now produce in-app notifications.
-- The original CHECK was unnamed, so PostgreSQL named it
-- notifications_event_type_check. Recreate it with the same types plus
-- DirectMessage; no data backfill is needed.

ALTER TABLE notifications
    DROP CONSTRAINT IF EXISTS notifications_event_type_check;

ALTER TABLE notifications
    ADD CONSTRAINT notifications_event_type_check CHECK (event_type IN (
        'Mention', 'Assignment', 'Reply', 'FileShare', 'ContentUpdate',
        'TaskCompleted', 'Invitation', 'RoleChange', 'WorkspaceActivity',
        'DirectMessage'
    ));
