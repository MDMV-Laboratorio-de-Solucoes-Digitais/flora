-- 166 / G1: identity is bound by the OIDC provider subject (024).
-- The previous index was not unique, so concurrent first logins could insert two
-- users with the same subject. Fail closed: if duplicates already exist the index
-- creation aborts and the operator must reconcile identities manually; accounts are
-- never merged automatically.
DROP INDEX IF EXISTS idx_users_oidc_subject;
CREATE UNIQUE INDEX IF NOT EXISTS idx_users_oidc_subject_unique
    ON users (oidc_subject)
    WHERE oidc_subject IS NOT NULL;
