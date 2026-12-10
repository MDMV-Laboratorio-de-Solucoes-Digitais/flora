# Release — 196 first real release (v0.39.0)

- Slug: `196-release-v0.39.0`
- SemVer: `0.27.0 -> 0.39.0` (MINOR; first tagged release).
- Rationale: the documentary ledger reaches **0.38.0** (`.specify/releases/193-rate-limit-wiring/release.md`), and **0.27.0 was already used** by cycle 150 (`150-dm-edit-delete`). The first immutable tag must therefore be the next MINOR after the documented line: **0.39.0**. No tag existed before, so no released version is modified (SemVer 2.0.0 rules 3-4). The 195 planning doc (`195-release-v0.27.0`) is superseded and was never tagged.
- Changelog:
  - Aligns the six Rust manifests to `0.39.0` (`[workspace.package]`).
  - Keeps the `flora-search` path dependency without the stale `version = "0.1.0"` pin. The pin breaks full resolution/build (`cargo metadata` with `^0.1.0` finds only 0.39.0); the lockstep jq alone would pass, so the pin removal is required for the release pipeline's build/SBOM, not for the jq check.
  - Updates `Cargo.lock`.
- Rollback: a published tag is immutable (SemVer rule 3). If the workflow fails before publishing, delete the draft/tag only with SWE approval and re-tag the corrected commit; if a published release is wrong, issue a new PATCH version — never move the tag.
- Communication: annotated tag message becomes the release notes (`--notes-from-tag`); the workflow publishes the CycloneDX SBOM and checksums.

## Operational sequence (SWE)
1. Merge this bump to `dev` (agent, triad).
2. Promote `dev -> main` (SWE merges the promotion PR).
3. On `main` head, create and push the annotated tag:
   `git tag -a v0.39.0 -m "Flora v0.39.0" <main-sha> && git push github v0.39.0`
4. `release.yml` validates lockstep, generates the SBOM, creates the draft, attaches assets, publishes and verifies.
