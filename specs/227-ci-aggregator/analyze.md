# Analyze 227 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 2 | T001 | yes |
| FR-003 | 3 | T002 | yes |
| FR-004 | 4 | T003 | yes |
| FR-005 | 5 | T004 | yes |

## Order check
Workflows (T001) → oráculo (T002) → canários (T003) → switch (T004) → provas/PR (T005/T006). T002/T003 dependem dos nomes exatos de T001.

## Ambiguities resolved here
- Agregador **por workflow** (2 contextos), não um global: jobs de workflows diferentes não podem estar no mesmo `needs:`; um agregador via `workflow_run` foi rejeitado por complexidade/frágil semantics de cancelamento.
- `dependency-review` em push/schedule nasce `skipped` pelo seu `if:` PR-only; o rust-gate aceita `skipped` **somente** nesse caso (evento != pull_request) e falha em `failure`/`cancelled` sempre — espelha a semântica atual do contexto required (skip conta como sucesso no GitHub, registrado no oráculo).
- Lógica do gate só via env + shell (sem `if:` de step): o canário rejeita `if:` de step inesperado em jobs required; env mantém o contrato legível e testável localmente com amostras.
- A troca de proteção **não** está neste PR: o switch workflow nasce dry-run e a aplicação é janela posterior à promoção (evidência em validations), para o rollback ser um PUT com os 4 contextos antigos.
- R6: `227-T001`…`227-T006` mapeados no corpo do PR (precedente 224/225/226 do ALVO).

## Risks
- Oráculo `--remote` (auditoria diária) divergirá entre o merge deste PR e a janela de troca: esperado e documentado — a auditoria é advisory; o merge gate local (sem `--remote`) segue verde por construção (jobs validados).
- Percentual de falso-negativo do agregador: coberto por canário no próprio PR (agregadores executam e precisam concluir SUCCESS).

## Verdict
Consistent. Proceed to implementation.
