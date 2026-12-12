-- 191: users provisioned by an administrator with a known initial password must
-- rotate it on first use (OWASP ASVS forced-change; deferred item from the
-- lights-out INBOX, qualification 137). Default false keeps every existing
-- account (OIDC, bootstrap, self-registered) untouched.
ALTER TABLE users
    ADD COLUMN IF NOT EXISTS must_change_password BOOLEAN NOT NULL DEFAULT false;
