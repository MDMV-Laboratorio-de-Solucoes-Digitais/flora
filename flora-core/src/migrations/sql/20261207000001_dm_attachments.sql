-- One optional attachment per direct message.
-- Bytes live in local storage (same provider as files); these columns hold the
-- metadata needed to authorize and serve the download. The CHECK enforces
-- all-or-nothing so a partially written attachment can never be served.

ALTER TABLE dm_messages
    ADD COLUMN IF NOT EXISTS attachment_name TEXT,
    ADD COLUMN IF NOT EXISTS attachment_mime TEXT,
    ADD COLUMN IF NOT EXISTS attachment_size_bytes BIGINT,
    ADD COLUMN IF NOT EXISTS attachment_checksum TEXT,
    ADD COLUMN IF NOT EXISTS attachment_path TEXT;

ALTER TABLE dm_messages
    ADD CONSTRAINT dm_messages_attachment_complete CHECK (
        (
            attachment_name IS NULL
            AND attachment_mime IS NULL
            AND attachment_size_bytes IS NULL
            AND attachment_checksum IS NULL
            AND attachment_path IS NULL
        )
        OR (
            attachment_name IS NOT NULL
            AND attachment_mime IS NOT NULL
            AND attachment_size_bytes IS NOT NULL
            AND attachment_size_bytes > 0
            AND attachment_checksum IS NOT NULL
            AND attachment_path IS NOT NULL
        )
    );
