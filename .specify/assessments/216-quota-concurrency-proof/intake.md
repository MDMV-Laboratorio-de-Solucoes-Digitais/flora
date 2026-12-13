# Idea Intake: concurrent quota proof (Seed checklist item 5)

- **Slug**: 216-quota-concurrency-proof
- **Created**: 2026-12-13
- **Source**: repo inspection during orchestration opening (checklist item 5 "quota concorrente" in OBJETIVO.md)
- **Type**: improvement
- **Desvios**: rota curta (§6 do prompt de assess completo): 1 eixo sequencial sem spawn — o código e o teste sequencial existentes foram inspecionados pelo orquestrador; shape mínimo com do-nothing; decide integral.

## Idea (as captured)

> The Seed checklist lists "quota agregada concorrente" as a remaining robustness residual. Inspection shows the implementation already serializes quota checks with ordered advisory locks (`pg_advisory_xact_lock` org→workspace) and an existing sequential contract (`db_aggregate_quota_rejects_second_upload`), but no contract drives concurrent uploads — the concurrent claim is unproven.

## Restated

Prove (or refute) with a DB contract that simultaneous uploads cannot jointly exceed the aggregate byte quota, and correct the checklist record accordingly.

## Origin & Context

- **Raised by**: orchestrator during §3 inventory of the 80/20 cycle, 2026-12-13.
- **Trigger**: checklist item (5) still lists concurrent quota as open; code inspection shows the mechanism exists (`flora-core/src/repositories/file_repository.rs:67-126`) without concurrent proof.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — does the existing advisory-lock serialization actually hold under truly simultaneous HTTP uploads (blob staging happens outside the quota tx)?] (answerable by the contract itself)
