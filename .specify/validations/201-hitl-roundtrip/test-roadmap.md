# Test roadmap — 201 HITL round-trip (D15)

- Escopo/IDs: `DOC-201a`→CORREÇÃO D15 (`.specify/bugs/d15-hitl-receipt-contract-unilateral/`): executar a verificação round-trip RT-001…009 planejada e nunca executada; fluxo de bug (assess→fix→test, Anexo C) com comportamento preservado: nenhum código Flora muda unless drift provado.
- Pré-condições: worktree própria `.specify/queue/worktrees/201-hitl-roundtrip` de `github/dev@7eccd6a86`; árvore irma `MDMV-Autonoma` presente no disco (import somente-leitura); segredo = vetor público de teste do fonte Flora.
- Superfície: CLI (sem UI) — `N/A — sem superfície de usuário`.
- Rollback: revert do merge (script + docs; nenhum runtime tocado, exceto fix mínimo se drift for provado).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `python3 scripts/contract/check_hitl_receipt_roundtrip.py` | 11/11 PASS exit 0 (incl. RT-004b-DIVERGENCE documentada) | sim |
| 2 | `python3 scripts/contract/check_hitl_receipt_roundtrip.py --self-test` | PASS (detecta corrupção) | sim |
| 3 | `cargo test -p flora-api hitl_receipt` | vetor canônico + rejeições verdes | sim |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS pisos intactos (15/156) | sim |
| 5 | Tríade no PR: CI head exato + ACR independente | required SUCCESS; ACR sem blocker | parcial (ACR) |

Fora de escopo: editar a Autonoma (divergência RT-004b → INBOX dela), wiring do harness no CI (runner sem árvore irmã — oportunidade registrada), qualquer mudança no envelope sem drift provado.
