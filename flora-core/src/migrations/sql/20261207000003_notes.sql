-- Lightweight markdown notes scoped to a workspace (Fase 7 first slice, no CRDT).

CREATE TABLE IF NOT EXISTS notes (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    author_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title VARCHAR(255) NOT NULL,
    content TEXT NOT NULL DEFAULT '',
    is_deleted BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT notes_title_len CHECK (char_length(title) BETWEEN 1 AND 255),
    CONSTRAINT notes_content_len CHECK (char_length(content) <= 50000)
);

CREATE INDEX IF NOT EXISTS idx_notes_workspace_updated
    ON notes (workspace_id, updated_at DESC)
    WHERE is_deleted = false;
CREATE INDEX IF NOT EXISTS idx_notes_org ON notes (organization_id);

ALTER TABLE notes ENABLE ROW LEVEL SECURITY;
