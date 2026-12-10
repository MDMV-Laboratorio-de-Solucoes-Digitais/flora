-- 166 / G2: RP-initiated logout needs the verified ID token as `id_token_hint`.
-- The token is stored server-side with the session and never returned to the browser.
ALTER TABLE sessions ADD COLUMN IF NOT EXISTS id_token_hint TEXT;
