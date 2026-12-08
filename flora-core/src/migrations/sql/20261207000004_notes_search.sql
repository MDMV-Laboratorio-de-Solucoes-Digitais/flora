-- Postgres FTS for workspace notes, same shape as messages/tasks/files.

ALTER TABLE notes
    ADD COLUMN IF NOT EXISTS search_tsv tsvector
    GENERATED ALWAYS AS (
        to_tsvector(
            'simple',
            replace(replace(replace(coalesce(title, ''), '-', ' '), '.', ' '), '_', ' ')
            || ' '
            || replace(replace(replace(coalesce(content, ''), '-', ' '), '.', ' '), '_', ' ')
        )
    ) STORED;

CREATE INDEX IF NOT EXISTS idx_notes_search_tsv
    ON notes USING GIN (search_tsv)
    WHERE is_deleted = false;
