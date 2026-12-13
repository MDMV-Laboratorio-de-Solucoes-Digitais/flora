# Analyze 222 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 2 | T001 | yes |
| FR-003 | 3 | T001 | yes |
| FR-004 | 4 | T002 | yes |

Assess items 1–3 (ADOPT) → T001; item 4 (AVOID purge completo) e 5 (DEFER janitor) fora por desenho.

## Order check
Trait (T001a) → impl (T001b) → service (T001c) → provas (T002) → PR (T003). Compilação intermediária quebra entre passos — esperado; a prova é no fim de T001.

## Ambiguities resolved here
- Homônimos: `soft_delete`/`restore`/`purge_old` existem em outros traits (Task/Message/Channel) com consumidores vivos — a remoção é escopada ao `FileRepository`/`FileService`; o grep de aceite filtra por arquivo/domínio.
- `restore_file` de canais (rota viva) não é o método removido — domínios distintos, nomes distintos nos call sites.
- Se o compilador acusar chamador oculto, o método volta endurecido na Option 3 do assess (decisão registrada), nunca ressuscitado como estava.

## Risks
- Chamador oculto via re-export: mitigado por `--all-targets`.
- Leg de arquivos pode exercitar restore/purge via HTTP se existir rota esquecida — o grep na API já mostrou zero; a leg executada é a prova final (A1).

## Verdict
Consistent. Proceed to taskstoissues (R6: `222-T001`… keys) and implementation.
