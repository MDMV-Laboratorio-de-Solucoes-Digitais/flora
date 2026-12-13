# Fix — generate the attestation the verify step expects

Change in `.github/workflows/release.yml` only:
- Job permissions: add `id-token: write` and `attestations: write` (required by the attestation action; least-privilege comments kept).
- New step after Attach/pre-Publish: `actions/attest-build-provenance` SHA-pinned to v4.2.2 commit `4d101475…`, `subject-path: ${{ env.SBOM }}` — binds provenance to the exact SBOM bytes that were checksummed and uploaded.

Preserved: every other step byte-identical; published release v0.40.0 untouched (its missing attestation is a recorded gap from the pre-fix pipeline, not retrofitted).
