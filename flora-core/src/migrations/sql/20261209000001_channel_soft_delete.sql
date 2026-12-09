-- Cycle 187: soft-delete for channels (mirrors tasks/files/messages).
-- Deleting a channel now marks it instead of destroying the row (and its
-- messages via the FK cascade); restore clears the mark. Additive only:
-- existing rows default to not-deleted.
ALTER TABLE channels
    ADD COLUMN is_deleted BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN deleted_at TIMESTAMPTZ;

CREATE INDEX idx_channels_is_deleted ON channels(is_deleted) WHERE is_deleted = FALSE;
