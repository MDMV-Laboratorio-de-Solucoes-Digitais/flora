# Fix — enable repository release immutability (no pipeline change)

- Enabled immutable releases for the repository via the REST API: `PUT /repos/{owner}/{repo}/immutable-releases` (admin, no body) → `GET` now returns `{"enabled":true,"enforced_by_owner":false}` `[EV]` 2026-12-13, under the SWE's explicit authorization for the release acts.
- Reverted the attest-build-provenance step + extra permissions first proposed here: wrong attestation type/subject/predicate for `gh release verify` (ACR r1, critical). The pipeline needs **no** change: with immutability on, publishing auto-generates the release attestation the Verify step expects.
- Effect scope: future releases only. v0.40.0 stays mutable without attestation (documented gap).
