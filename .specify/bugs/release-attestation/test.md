# Test — release attestation fix (2026-12-13)

| Step | Observed | Result |
|---|---|---|
| Reproduce/incident | run 49173491684: SBOM generated, draft created, assets attached, published — then `gh release verify` failed `no attestations for tag v0.40.0` (exit 1) | reproduced |
| Published release integrity | `gh release view v0.40.0`: draft=false, assets `checksums.txt`+`flora-sbom.cdx.json` uploaded; downloaded SBOM sha256 = `f5665baa88de…` matches `checksums.txt` | PASS |
| Action pin resolution | `actions/attest-build-provenance` latest release v4.2.2 → commit `4d101475d8b20a2381f78447822ac1eab6504dd8` via GitHub API | PASS |
| YAML + validators | workflow parses (PyYAML); `check_deploy_workflows.py` PASS; canaries self-test PASS | PASS |

Live proof pending: next tag run on the fixed pipeline (promotion of this fix by the SWE, then the following version tag) must end with Verify green. The v0.40.0 release itself remains without attestation (documented gap, not retrofitted).
