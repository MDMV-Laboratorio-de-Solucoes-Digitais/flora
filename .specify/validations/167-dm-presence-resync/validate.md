# Validate - 167

Veredito: approve (gates frontend verdes; e2e provado na CI remota do PR).

- FR-001 (resync no catchup do WS) -> T001, diff de 2 linhas + comentário em `dms/+page.svelte:455-459`.
- FR-002 (best-effort; catchup de mensagens intocado) -> `refreshPresence` existente engole erro (`:264-266`); `catchUpConversation` inalterado.
- FR-003 (evento realtime preservado) -> `onPresence` intocado.
- SC-001 -> S1 PASS (check/lint/unit).
- SC-002 -> S2 BLOCKED por DB local compartilhado com sessões ativas (não mutado; justificativa no evidence).
- SC-003 -> S3 CI remota.

Rollback: reverter merge (1 linha).
