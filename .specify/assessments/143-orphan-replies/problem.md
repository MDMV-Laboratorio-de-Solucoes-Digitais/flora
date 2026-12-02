# Problem — 143: Respostas de thread visíveis após exclusão do pai

1. **Respostas invisíveis**: excluir a mensagem-pai (pelo autor, via UI) remove o card onde as respostas são renderizadas; as respostas continuam persistidas e retornadas pela API, mas nunca aparecem — o leitor perde o histórico de forma silenciosa.
2. **Mesma falha pelo realtime**: um `MessageDeleted` recebido pelo WebSocket remove o pai do store; as respostas continuam no store e somem da tela pelo mesmo mecanismo.
3. **Drift documental do ciclo 141**: `evidence.md`/`converge.md` citam 110 testes (o correto é 111) e `plan.md` referencia `#message-action-<id>`, que não existe (o código usa `#message-edit-btn-<id>`/`#message-delete-btn-<id>`).
