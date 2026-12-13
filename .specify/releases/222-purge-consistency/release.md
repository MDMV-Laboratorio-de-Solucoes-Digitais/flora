# Release record — 222 purge consistency

## Changelog
- Removed dead, inconsistent file-deletion surface: `FileService::{delete_file, restore_file, purge_old_files}` and the corresponding `FileRepository` pool methods (`soft_delete`, `restore`, `purge_old`). The live DELETE flow (tenant-tx soft-delete, blob removal after commit) is unchanged. No behavior changes.

## SemVer
Refactor/cleanup, behavior-preserving → **PATCH** proposed at tag time. No version bump in this PR.

## Rollback
Revert the removal commits. A future retention janitor must be re-added FORCE-safe (capture storage paths, delete rows in a definer/tenant transaction, remove blobs after commit).

## Communication
None operator-facing: no endpoint or behavior changes. This closes the "purge↔DB" robustness residual from the Seed checklist by elimination.
