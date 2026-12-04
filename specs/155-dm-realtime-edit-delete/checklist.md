# Checklist - 155

## Especificação
- [x] Comportamento observável e consumidor nomeado.
- [x] Histórias independentes (update, delete, não regressão).
- [x] Edge cases de commit, update/delete, preview, duplicação.
- [x] Non-goals explícitos.
- [x] Zero migration/dependência.

## Arquitetura
- [x] Eventos no alvo Conversation; canais ignoram.
- [x] Assinatura/participante revalidados.
- [x] Publicação após commit, best-effort.
- [x] Cliente separado do `messageStore`.
- [x] Dedupe por id; preview recalculado.

## Testes
- [x] Unit backend update/delete.
- [x] Unit frontend dispatch/cleanup.
- [x] E2E Bob edita/exclui.
- [ ] Evidência preenchida.
- [ ] ACR independente.

## Operação
- [x] Rollback sem dados.
- [x] Multi-instância documentada como fora de escopo.