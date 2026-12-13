# Test — release attestation fix (2026-12-13)

| Step | Observed | Result |
|---|---|---|
| Incident | run 49173491684: published, then Verify failed `no attestations for tag v0.40.0 (sha1:32ed3928…)` — the sha1 tag-digest lookup key | reproduced |
| Release integrity | downloaded SBOM sha256 `f5665baa88de…` = `checksums.txt`; release `isDraft=false` with both assets | PASS |
| Wrong-fix detection | ACR r1: attest-build-provenance produces SLSA provenance over the SBOM digest, but verify fetches predicate `release/v0.1` by tag sha1 — triple mismatch | adopted |
| Immutability API | GET `immutable-releases` → `enabled:false` (before) → PUT (no body) → GET `enabled:true` `[EV]` | PASS |
| Pipeline diff | release.yml back to byte-identical dev version (attest step reverted); PR is docs-only | PASS |

Live proof pending: the next version tag run on this repository must end with Verify green (attestation auto-generated at publish).
