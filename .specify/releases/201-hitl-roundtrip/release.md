# Release — 201 HITL round-trip (D15)

- Slug: `201-hitl-roundtrip`
- SemVer (documental): PATCH — verification harness + bug-record updates; no runtime behavior change, no bump in this PR.
- Changelog:
  - `scripts/contract/check_hitl_receipt_roundtrip.py`: executes the D15 RT-001…009 plan against the current MDMV-Autonoma validators (read-only import), with the fixture extracted from the Flora emitter's golden vector constants; `--self-test` proves the harness detects corruption. Result: 11/11 PASS, exit 0.
  - Bug D15 (`d15-hitl-receipt-contract-unilateral`): status `proposta` → `aplicada e verificada`; test rows updated to executed results, including the RT-004b divergence (Autonoma ingest lowercases `next_stage` and accepts uppercase; Flora's emitter already rejects it). Divergence also filed as INBOX in MDMV-Autonoma.
- Rollback: revert the merge commit (harness + docs only).
- Communication: PR body; STATE/PROGRESSO notes; INBOX in MDMV-Autonoma.
