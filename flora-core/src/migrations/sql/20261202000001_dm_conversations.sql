-- Direct messages: 1:1 conversations scoped by organization.
-- Pairs are stored ordered (`participant_a < participant_b`) so the unique
-- constraint doubles as the canonical lookup key for get-or-create.

CREATE TABLE IF NOT EXISTS dm_conversations (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    organization_id UUID NOT NULL,
    participant_a UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    participant_b UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT dm_conversations_participant_order CHECK (participant_a < participant_b),
    CONSTRAINT dm_conversations_org_pair_unique
        UNIQUE (organization_id, participant_a, participant_b)
);

CREATE INDEX IF NOT EXISTS idx_dm_conversations_org_participant_a
    ON dm_conversations (organization_id, participant_a);
CREATE INDEX IF NOT EXISTS idx_dm_conversations_org_participant_b
    ON dm_conversations (organization_id, participant_b);

CREATE TABLE IF NOT EXISTS dm_messages (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    conversation_id UUID NOT NULL REFERENCES dm_conversations(id) ON DELETE CASCADE,
    organization_id UUID NOT NULL,
    sender_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT dm_messages_content_len CHECK (char_length(content) BETWEEN 1 AND 10000)
);

CREATE INDEX IF NOT EXISTS idx_dm_messages_conversation_created
    ON dm_messages (conversation_id, created_at);

ALTER TABLE dm_conversations ENABLE ROW LEVEL SECURITY;
ALTER TABLE dm_messages ENABLE ROW LEVEL SECURITY;
