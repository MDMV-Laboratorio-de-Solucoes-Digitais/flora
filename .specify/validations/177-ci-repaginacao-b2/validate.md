# Validate - 177 CI B2 (R4)

**Data**: 2026-12-08 | **HEAD local**: `f153bd8a9f60cb84d2456fc619ac1fd1d4ab5b84` [EV]
**Veredito**: **aprovado** — escopo local (gates determinísticos PASS). Não é aprovação de PR, merge, tag, release nem deploy.

## Parecer

A especificação `specs/177-ci-repaginacao-b2/spec.md` e a decisão `Veredito: go` (escopo `CI-177a`) foram atendidas nos quatro arquivos da fatia. A implementação é pré-existente nesta worktree; nenhum código, workflow, script ou gate foi alterado durante a validação. Os gates locais passaram no head examinado; canários e estado remoto seguem `[NV]` e não sustentam qualquer alegação de CI verde.

## Rastreabilidade

| FR / T | Evidência | Resultado |
|---|---|---|
| FR-001 / T-001 | passo 3 + leitura de `rust.yml` | outputs `ui`/`deps`/`shared`/`unknown` presentes [EV] |
| FR-002 / T-002 | passo 3 | `shared set mirrored in rust.yml (10 paths)` [EV] |
| FR-003 / T-003 | passo 3 | `unknown fallback present (23 patterns)`; canário `[NV]` |
| FR-004 / T-004 | passo 3 + passo 8 | advisory consideram `schedule`/domínio/`shared`/`unknown`; canário `shared` `[NV]` |
| FR-005 / T-005 | passo 9 | canário docs-only `[NV]` |
| FR-006 / T-006 | passos 3 e 5 | `required checks unchanged`, `no workflow-level paths`, `gate-integrity: PASS` (13 legs / 129) [EV]; head do PR `[NV]` |
| FR-007 / T-007 | passo 3 + passo 2 | `nightly full run present in both workflows`; YAML válido; run real `[NV]` |
| FR-008 / T-008 | passos 3 e 4 | `PASS (7 checks)` + cinco mutações com exit 1 [EV] |
| FR-009 / T-009 | passos 2, 5, 6, 7 | gate stdlib; oráculo e validador de deploy PASS [EV]; head do PR `[NV]` |
| FR-010 / T-010 | passo 1 + leitura de `decision.md` | Tier 4 intacto e DEFER com motivo/gatilho [EV]; canário vermelho `[NV/DEFER]` |

SC-001 (DoD no `STATE.md`) atendido no escopo `CI-177a`; SC-002 PASS no head local; SC-003/SC-004/SC-005 permanecem `[NV]` até PR, canários e medição pós-merge.

## Ressalvas obrigatórias

- Canários docs-only, `shared`, arquivo sem domínio e vermelho plantado: `[NV]`; o último depende de agregador Tier 4 (DEFER) e não há job agregador neste checkout.
- Run noturno real, checks required no head exato, ACR independente, merge em `dev` e medição pós-merge: `[NV]`. `gh pr list --head feature/177-ci-repaginacao-b2` → `[]` nesta data.
- Alterar contexto required, proteção, secrets, deploy, promoção `dev→main` ou cache entre confianças continua Tier 4 e human-gated; nada disso foi feito.
- A aprovação R4 é local e não substitui a revisão independente exigida para merge em `dev`.

## Rollback

Reverter o commit/PR dos quatro arquivos e reexecutar os gates locais; sem alterar proteção, required, secrets, deploy ou cache.
