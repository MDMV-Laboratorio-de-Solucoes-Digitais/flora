# Checklist - 154: realtime de DMs

## Especificação

- [x] Comportamento observável e consumidor nomeado (membro em `/dms`).
- [x] Histórias independentes e testáveis (live, segurança, não regressão).
- [x] Edge cases de commit, sem assinante, troca de conversa, reconexão e sessão.
- [x] Non-goals explícitos (edição/exclusão realtime, multi-instância, grupos).
- [x] Zero migration/dependência.

## Arquitetura

- [x] Alvo de hub tipado; canal e DM não se cruzam.
- [x] Assinatura validada por participante + organização antes de entrar no conjunto.
- [x] Publicação somente após commit; falha não altera 201.
- [x] Cliente DM separado do `messageStore` de canais.
- [x] Dedupe por `id` cobre eco REST + WS.

## Testes

- [x] Unit backend de serialização.
- [x] Unit frontend de subscribe/resubscribe/dispatch/cleanup.
- [x] E2E com dois usuários e captura.
- [x] Gates Rust e frontend definidos.
- [ ] Evidência preenchida com saídas reais.
- [ ] ACR independente registrado.

## Operação

- [x] Rollback sem dados.
- [x] Multi-instância documentada como fora de escopo.
- [x] Sessão de Bob restrita ao `dev-mint` e ao seed de desenvolvimento.
