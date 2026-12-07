# Validate - 170

Veredito: approve (gates Rust/frontend verdes; e2e remoto pendente).

- FR-001 (notificação do par com `/dms`) -> T002; contrato confere `target_id` da conversa e `target_url`.
- FR-002 (dedup + best-effort) -> T002; segunda mensagem mantém 1 não lida; falha só loga.
- FR-003 (autor não notificado) -> T002; contrato confere zero para Alice.
- FR-004 (label e destino seguro) -> T003; unit test de `notifications.ts` cobre `/dms` e rejeição de `/evil`.
- FR-005 (CHECK do banco) -> T001; migração recria a lista existente + `DirectMessage`.
- SC-001 -> E1/E2/E3 PASS. SC-002 -> E4 PASS (23/23). SC-003 -> E6 PASS. SC-004 -> E5 PASS (124).
- Rollback: reverter o merge (a migração do CHECK pode permanecer, aceitando um tipo a mais sem uso).
