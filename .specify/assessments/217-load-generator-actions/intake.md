# Idea Intake: load generator via GitHub Actions (spec 210 execution path)

- **Slug**: 217-load-generator-actions
- **Created**: 2026-12-13
- **Source**: SWE clarify decision Q6 (2026-12-13): "Actions gerador + staging alvo" for the R$0 load environment.
- **Type**: improvement
- **Desvios**: rota curta (§6): eixo único sequencial (harness/docs inspecionados pelo orquestrador, sem spawn); define/shape compactos; decide integral.

## Idea (as captured)

> Q6: qual caminho R$0 seguir para a carga/OOM real — GitHub Actions como gerador + staging Coolify como alvo (com sua atestação de caps), Oracle Always Free como alvo, dispositivo local extra como gerador, ou adiar? → "Actions gerador + staging alvo (Recomendado)"

## Restated

Provide the off-box k6 generator for the spec-210 load harness as a manual GitHub Actions workflow on a standard (free, public-repo) runner, targeting staging by default, so the real load run needs only operator attestation (caps) and a secret token.

## Origin & Context

- **Raised by**: SWE in the clarify interview (blocker Q6), choosing between researched R$0 paths (GitHub billing docs; Oracle Always Free docs; Google free tier docs — see research.md).
- **Trigger**: Seed checklist item (3) — real load/OOM remains `[NV]` for lack of an executable off-box generator path.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — does the staging host attest Seed-class caps (`docker stats`)?] (operator-provided at run time; the workflow documents the requirement and the run's label depends on it)
- [NEEDS CLARIFICATION: NC-2 — org-scoped token provisioning in the FLORA_LOAD_TOKEN secret] (operator act; workflow fails closed without it)
