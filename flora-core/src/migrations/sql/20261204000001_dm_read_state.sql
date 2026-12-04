-- Direct messages: per-participant read state.
-- New conversations start with both columns NULL ("nothing read yet").
-- Existing rows are backfilled to NOW() so their history is not reported as
-- unread; only messages created after the migration can count.

ALTER TABLE dm_conversations
    ADD COLUMN IF NOT EXISTS participant_a_last_read_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS participant_b_last_read_at TIMESTAMPTZ;

UPDATE dm_conversations
   SET participant_a_last_read_at = NOW(),
       participant_b_last_read_at = NOW()
 WHERE participant_a_last_read_at IS NULL
    OR participant_b_last_read_at IS NULL;
