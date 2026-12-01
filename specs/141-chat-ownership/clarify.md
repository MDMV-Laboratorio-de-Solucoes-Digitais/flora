# Clarify — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

- **Data**: 2026-12-01 · **Perguntas usadas**: 2 (máx. R3 = 3, uma por vez)

## Q1 — O vazamento legado deve esconder apenas o nome ou a mensagem inteira?

- **Opções**: (a) remover a mensagem da resposta; (b) preservar `sender_id` e anular `sender_name`/`sender_avatar_url`; (c) persistir a correção na leitura.
- **Decisão**: (b). A mensagem continua visível (histórico íntegro), o metadado alheio cessa e nenhuma escrita não solicitada acontece na leitura. A UI já tem fallback genérico (`chat.author`).

## Q2 — Edição inline ou modal?

- **Opções**: (a) inline na linha da mensagem, com Salvar/Cancelar; (b) modal na linha com o mesmo formulário.
- **Decisão**: (a). Menos superfície, menos armadilhas de a11y e consistente com o padrão do quadro de tarefas (139/140); o modal só se o inline se mostrar insuficiente.

## Registro

Nenhum requisito ficou ambíguo após `spec.md`; não houve terceira pergunta.
