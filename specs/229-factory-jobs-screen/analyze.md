# Analyze: Tela de jobs da fábrica no Flora

**Data**: 2026-12-20 · **Head**: `71604332d` + artefatos do ciclo
**Artefatos**: `spec.md` · `plan.md` · `checklists/requirements.md` · `tasks.md` · assessment herdado da 202 · constituição Flora v1.4.0
**Modo**: read-only; esta análise só escreve este arquivo.

## Cobertura FR → tarefa

| FR | Tarefas | Coberto |
|---|---|---|
| FR-001 | T001, T004, T005 | sim |
| FR-002 | T003, T004, T005, T006 | sim |
| FR-003 | T004, T005 | sim |
| FR-004 | T001, T002, T007, T008, T009 | sim |
| FR-005 | T002, T008, T010 | sim |
| FR-006 | T011 | sim |
| FR-007 | T012 | sim |
| FR-008 | T013 | sim |
| FR-009 | T004, T005, T009, T010 | sim |
| FR-010 | T014 | sim |
| FR-011 | T004, T005 | sim |
| FR-012 | T002, T014, T015 | sim |
| FR-013 | T005 (sem import cruzado), T016 | sim |

Nenhuma FR órfã; nenhuma tarefa sem FR (T016/T017 são gate/entrega).

## Consistência spec → plan → tasks

- Terminologia estável (`FactoryQueueResponse`, `QueueItem`, `ChecklistCriterion`, `ViewPreference`).
- DAG acíclico: tipos/fixtures → spike de authz → rota → UI → formatos → mídia → a11y/E2E → PR.
- Gate nomeado (check, lint, vitest server, build, CI `ci-gate`); `dev → main` SE-gated.
- Sem segredo, path de outra sessão ou placeholder residual.

## Achados

### Críticos

Nenhum.

### Altos

Nenhum.

### Médios

- **Permissão concreta `[NV]`**: `factory:read` pode exigir mudança em Rust/seed; T006 é spike e pode escalar ao SE.
- **Integração real com o hub `[NV]`**: o endpoint está no PR #1585 do `mdmv-dark-factory`, pendente de merge; as fases 0–4 usam fixtures do contrato.

### Baixos

- Capturas before/after exigem app real (Postgres + API + Playwright); a fase 5 é a mais cara e fica isolada.
- O assessment herdado vive com slug da 202; é evidência reaproveitada, não um novo funil.

## Constitution Check (Flora v1.4.0)

- I Visão/filosofia: PASS (capacidade interna pequena).
- II Teste do VPS: PASS (nenhum componente novo de infra).
- III Trait-driven: PASS (porta injetada; UI não conhece HTTP).
- IV Rigor/lint: PASS por desenho (strict, sem `any`, estados de erro, ARIA).
- V SDD/test-first: PASS (artefatos + TDD nas tarefas).
- VI Commits/PR: PASS (commits atômicos, `gh`, merge em `dev` com CI verde).

## Veredito

**READY** — 0 conflitos bloqueantes. A implementação pode seguir o `tasks.md`; os `[NV]` são spikes nomeados (permissão, integração real), não bloqueios da especificação.
