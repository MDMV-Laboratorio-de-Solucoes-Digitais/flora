# Bug assessment — release verify expects attestation the pipeline never generates

- **Report**: after the SBOM invocation fix (#934), the recreated `v0.40.0` tag run (49173491684) generated the SBOM, created the draft, attached assets and **published** — then failed at Verify: `no attestations for tag v0.40.0 (sha1:32ed39283aaba4ac9c7c5de9e5a5b5d40ce7bc44)`.
- **Current**: release v0.40.0 is live with verified assets (SBOM sha256 matches `checksums.txt`) but carries **no attestation**. Repository `immutable=false` at the time `[EV]` (REST API).
- **Root cause (corrected via ACR r1)**: `gh release verify` looks up a GitHub-generated **release attestation** (predicate `https://in-toto.io/attestation/release/v0.1`, subject `sha1:<tag-object>`), which GitHub auto-generates only when publishing an **immutable** release. An artifact-provenance attestation over the SBOM bytes (different digest/predicate) does not satisfy it — the first fix attempt (attest-build-provenance step) was therefore wrong and has been reverted.
- **Expected**: future releases are immutable and carry the release attestation automatically; the existing Verify step then passes unchanged.
- **Preserved**: published release v0.40.0 untouched (its missing attestation is a recorded gap from the mutable era, not retrofitted); all pipeline steps unchanged.
