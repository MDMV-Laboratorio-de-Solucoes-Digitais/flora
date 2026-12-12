# Release — 231 SECURITY DEFINER prep (spec 213)

- Slug: `231-secdef-prep`
- SemVer (documental): MINOR — nova camada de lookups pré-tenant executável sob role restrito; no bump in this PR. O flip de credencial do ADR-0006 **não** faz parte desta release.
- Changelog:
  - `feat(db)`: migration `20261212000001` adds seven `SECURITY DEFINER` lookup functions (`flora_lookup_session_by_jti`, `flora_lookup_user_by_oidc_subject`, `flora_lookup_user_by_email`, `flora_lookup_user_for_password_auth`, `flora_lookup_membership`, `flora_lookup_memberships_by_user`, `flora_lookup_org_by_idp`) with fixed `search_path`, `REVOKE ALL FROM PUBLIC`, and guarded ownership/grants to the new dedicated `flora_secdef` BYPASSRLS definer role (table SELECTs granted to the definer; EXECUTE only to `flora_app` when present). The no-secret user variants always return a NULL `password_hash`; only the password-auth function returns the full row.
  - `feat(db)`: pool repository lookups (`find_by_jti`, `find_by_email`, `find_by_oidc_subject`, `find_by_user_and_organization`, `find_by_user_id`, `find_by_idp_org_id`) now read through those functions; new `find_for_password_auth_by_email` serves password login exclusively. Transactional (`_in_tx`) variants and all writes are untouched.
  - `feat(db)`: `scripts/db/bootstrap_tenant_roles.sql` gains the authoritative secdef section (role creation, function ownership transfer, EXECUTE grants), converging with the migration's guarded block in either run order.
  - `test`: `db_secdef_lookups_without_guc` contract proves lookups resolve with no tenant GUC under a non-owner role while direct table reads return zero rows, unknown keys resolve nothing, an ungranted role is denied, and function ownership is the definer role; `tenant_isolation` floor 9→10.
- Rollback: revert the merge commit; on already-migrated databases drop the seven functions (and optionally the `flora_secdef` role) with a compensating migration — repository code returns to direct table reads, behavior-identical under the current superuser pool.
- Communication: PR body (screenshots N/A — backend-only); STATE/PROGRESSO notes.
