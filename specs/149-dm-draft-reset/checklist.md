# Checklist - 149: Limpar rascunho ao trocar de conversa em DMs

## Completude

- [x] Os três gatilhos de troca estão especificados (FR-001, FR-002, FR-003).
- [x] A preservação na mesma conversa e em falha de envio está explícita (FR-004).
- [x] Há reprodução e2e obrigatória do defeito (FR-005).
- [x] Não-objetivos delimitam rascunhos por conversa, persistência e backend.

## Clareza

- [x] "Trocar de conversa" é definido como mudança de `selectedConversationId`, não como qualquer refresh ou clique.
- [x] O comportamento de clique repetido e reabertura idempotente está descrito sem ambiguidade.
- [x] O fluxo de envio permanece inalterado: limpeza só no sucesso, texto preservado no erro.
- [x] A cobertura e2e nomeia os caminhos de clique e abertura e o resultado "campo vazio".

## Consistência

- [x] FR-001..FR-005 cobrem integralmente as user stories P1 e P2.
- [x] A spec está alinhada ao concept (limpar na troca) e à decision (go, `CORRECAO`, 1125/3125).
- [x] O plan referencia as mesmas funções e linhas do research (`dms/+page.svelte:97-181`).
- [x] Nenhum requisito implica mudança de API, schema, migration ou contrato.

## Testabilidade

- [x] O estado do composer (`textarea` por label) é observável no e2e.
- [x] O botão de envio desabilitado distingue composer vazio de texto residual.
- [x] A limpeza determinística de `dm_messages`/`dm_conversations` evita falso negativo/positivo entre execuções.
- [x] Falha de envio e no-op são verificáveis por comportamento, sem mocks de backend.

## Escopo

- [x] A mudança cabe em um arquivo Svelte e um arquivo de teste.
- [x] Não há dependência nova, migration, i18n ou alteração de backend.
- [x] Rollback é revert do merge.
- [x] Evidência de execução será anexada em `.specify/validations/149-dm-draft-reset/evidence.md` por T003.
