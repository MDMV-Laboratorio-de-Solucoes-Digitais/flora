> **Superseded (2026-12-10):** this planning version was never tagged. `0.27.0` had already been used by cycle 150 and sits below the documented `0.38.0` line; see `196-release-v0.39.0`.

# Release — 195 first real release (v0.27.0)

- Slug: `195-release-v0.27.0`
- SemVer: `0.1.0 -> 0.27.0` (MINOR; first tagged release).
- Rationale: the repository documents releases up to `0.26.5` in `.specify/releases/`; `0.27.0` continues that documented line as a MINOR (new functionality since the last documented release). SemVer 2.0.0 rule 4 keeps `0.y.z` as initial development, so the public API is not declared stable yet. Bump/tag remain SWE decisions.
- Changelog:
  - Aligns the six Rust manifests with the documented release line (`[workspace.package] version = "0.27.0"`).
  - Removes the `version = "0.1.0"` pin from the `flora-search` path dependency in `flora-tests/Cargo.toml`; the pin would fail the release workflow's six-manifest lockstep on every future bump.
  - Updates `Cargo.lock` for the new workspace version.
- Rollback: a published tag is immutable (SemVer rule 3). If the release workflow fails before publishing, delete the draft/tag only with SWE approval and re-tag the corrected commit; if a published release is wrong, issue a new PATCH version — never move the tag.
- Communication: annotated tag message becomes the release notes (`--notes-from-tag`); the workflow publishes the CycloneDX SBOM and checksums.

## Sequência operacional (SWE)
1. Merge this bump to `dev` (agent, triad).
2. Promote `dev -> main` (SWE merges the promotion PR).
3. On `main` head, create and push the annotated tag:
   `git tag -a v0.27.0 -m "Flora v0.27.0" <main-sha> && git push github v0.27.0`
4. The `release.yml` workflow validates lockstep, generates the SBOM, creates the draft, attaches assets, publishes and verifies.
