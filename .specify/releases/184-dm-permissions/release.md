# Release — 184 (documental 0.37.6 -> 0.37.7)

- FR-001..FR-007 (specs/184-dm-permissions/spec.md): declared-permission
  enforcement on DM post/edit/delete/attachment (181 channel lists;
  authorship unchanged; no peer moderation bypass in 1:1 DMs); DM page
  gates composer/attach/edit/delete with the same lists.
- Contracts: dms 23->24 (gate total 136->137); DM seed fixture gains the
  production Member set; two author-delete tests act via a deleter role.
- Rollback: revert the merge commit on dev; no schema migration.
- Version bump/tag remain SWE decisions (manifests stay 0.1.0).
