# Analyze 218 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 2 | T002 | yes |
| FR-002 | 2 | T002 | yes |
| FR-003 | 2, 3 | T002, T003 | yes |
| FR-004 | 2, 3 | T002, T003 | yes |
| FR-005 | 2, 3 | T002, T003 | yes |
| FR-006 | 2 | T002 | yes |
| FR-007 | 1 | T001 | yes |
| FR-008 | 2, 4 | T002, T004 | yes |

Every FR maps to a task; no orphan scope. Assess items 1–3 (ADOPT) viram T001–T004; item 6 (DEFER bump-PR do bot) e itens AVOID ficam fora por desenho do decide.

## Order check
Config (T001) → workflow (T002) → simulação local (T003, prova A1 do concept sobre o histórico real) → gates (T004) → PR (T005). T003 depende só do cog local + tag temporária apagada em seguida.

## Ambiguities resolved here
- Bootstrap sem tag: `cog bump --auto --dry-run` sugere `0.1.0` ignorando o Cargo `[EV]` — por isso FR-003(a) sugere `v<Cargo>`; a regra (c) cobre tag < Cargo pelo mesmo motivo (o assert do `release.yml` garante tag == Cargo no ato do release, então as duas fontes nunca divergem num estado são).
- `cog check` em histórico completo falharia com 1681 não-CC legados `[EV]` — FR-005 limita ao intervalo pós-tag e degrada o bootstrap para aviso registrado, sem `continue-on-error` silencioso: runs vermelhos de prep são sinal, o workflow não é required check.
- Stderr do `cog changelog` tem ruído de merge/legado mesmo com rc=0 `[EV]` — FR-004 o preserva como arquivo de evidência em vez de descartar.
- Nome `release-prep.yml` não colide com a detecção de deploy do validador (varredura por secrets de webhook) — FR-008/T004 provam.

## Risks
- `taiki-e/install-action` não conhecer o tool `cocogitto@7.0.0` (A1 residual): falha ruidosa no primeiro dispatch; fallback seria download pinado por URL+sha256 — registrado, não implementado preventivo.
- O primeiro merge real em `main` é a prova definitiva do gatilho (o dispatch manual permite ensaio antes, sem esperar promoção).
- Tag temporária local da simulação: criada e apagada no mesmo script, nunca empurrada; se o processo morrer no meio, resta tag local inofensiva (não sobe sem push explícito).

## Verdict
Consistent. Proceed to taskstoissues (R6: `218-T001`… keys) and implementation.
