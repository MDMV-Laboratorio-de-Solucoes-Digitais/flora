# Evidence — 201 HITL round-trip (D15)

- Head base: `github/dev@7eccd6a86`; branch `feat/201-hitl-roundtrip`; data: 2026-12-10.
- Venue: CLI local headless; validadores da Autonoma importados somente-leitura da árvore irmã.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `python3 scripts/contract/check_hitl_receipt_roundtrip.py` | `16/16 PASS` exit 0 — RT-001 verify+ingest verified/approved; RT-003 `invalid_signature`; RT-004a `invalid_next_stage`; RT-005/006/007a/007b reasons Tier 4 exatos; RT-008 `receipt_not_verified`; RT-009 `invalid_producer_system`; RT-002 canonical bytes == vetor Rust | PASS |
| 1b | RT-004b (caixa alta re-assinado) | ingest **aceita** (`approved=True`) — divergência vs plano de 2026-11-21; normalização `.lower()` no ingest atual | PASS-com-divergência |
| 2 | `--self-test` | `SELF-TEST PASS: RT-001 detecta assinatura corrompida` | PASS |
| 3 | `cargo test -p flora-api hitl_receipt` | 3 passed | PASS |
| 4 | `check_gate_integrity.py` | PASS (executar na worktree antes do PR; ver corpo do PR) | PASS |
| 5 | CI remoto + ACR no PR | [NV] até o PR abrir; merge só com tríade | PENDING |

Correção ao plano original registrada em `.specify/bugs/d15-*/test.md` e INBOX da Autonoma (`INBOX-flora-hitl-rt004b-next-stage-case-2026-12-10.md`). Nenhum drift Flora→Autonoma encontrado; nenhum código de runtime alterado.
