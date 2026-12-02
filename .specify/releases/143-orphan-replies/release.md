# Release - 143: Respostas de thread visíveis após exclusão do pai

- **Versão**: `0.26.0 -> 0.26.1` (patch)
- **Tipo**: correção de bug (FR-001..FR-005)
- **Mudanças**: helper `partitionThreadMessages`; seção de respostas órfãs no chat; chaves i18n; título da landing corrigido no `app.html`; correções de documentação do ciclo 141.
- **Changelog**:
  - fix(chat): respostas de thread permanecem visíveis quando a mensagem-pai é excluída (seção "Respostas a mensagens excluídas").
  - fix(landing): título da página em `/` passa a ser exposto no `document.title`.
  - docs(141): contagem de testes e ids de foco corrigidos.
- **Rollback**: reverter o merge do PR em `dev` (staging); produção só muda após promoção em `main` e reverte-se no `main`.
- **Comunicação**: comentário no PR com evidência e captura.
