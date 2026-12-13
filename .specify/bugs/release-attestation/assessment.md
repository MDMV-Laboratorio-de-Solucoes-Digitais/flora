# Bug assessment — release verify expects attestation the pipeline never generates

- **Report**: after the SBOM invocation fix (#934), the recreated `v0.40.0` tag run (49173491684) generated the SBOM, created the draft, attached assets and **published** — then failed at "Verify release attestation and asset digest": `gh release verify` → `no attestations for tag v0.40.0`. The workflow's final step always expected a build-provenance attestation that no step ever produced.
- **Current**: release v0.40.0 is live with assets (SBOM sha256 matches `checksums.txt`, verified by download); the workflow run is red at the verify step; external `gh release verify-asset` also reports the missing attestation.
- **Expected**: the pipeline generates the attestation it verifies (provenance for the SBOM subject), so future tag runs end green with a verifiable chain.
- **Preserved**: published release v0.40.0 stays as-is (assets/checksums verified); all other steps unchanged. The missing attestation for this specific release is recorded here as a known gap — retroactive attestation from a different run context would not bind to this release's run, so it is not faked.
