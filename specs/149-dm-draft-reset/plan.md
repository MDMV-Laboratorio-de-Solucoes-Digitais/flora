# Plan - 149: Limpar rascunho ao trocar de conversa em DMs

## Arquivos

1. `apps/frontend/src/routes/(app)/dms/+page.svelte`
   - adicionar um helper local próximo às funções de seleção:
     `function clearDraftOnConversationChange(nextId: string) { if (nextId !== selectedConversationId) draft = ''; }`
     (ou equivalente que compare o id antes de zerar);
   - `refresh` (linhas 97-112): calcular o próximo id (`conversations.some(...) ? selectedConversationId : conversations[0]?.id ?? ''`), chamar o helper apenas quando houver mudança e então atribuir `selectedConversationId`;
   - `selectConversation` (linhas 114-119): manter o early return `if (id === selectedConversationId) return;` e limpar `draft` imediatamente antes/depois de atribuir o novo id;
   - `openConversation` (linhas 121-150): após `openDm(selectedMemberId)`, comparar `opened.id` com `selectedConversationId` e limpar `draft` somente se forem diferentes; não mover a limpeza para o `finally`;
   - **não** alterar `sendMessage`: a limpeza do sucesso (linha 174) permanece no `try`, e o `catch` continua preservando `draft`.
2. `apps/frontend/tests/e2e/seed-flow.e2e.ts`
   - no início do teste, estender o `runSql` de limpeza com `DELETE FROM dm_messages WHERE organization_id = '${ACME_ID}'::uuid; DELETE FROM dm_conversations WHERE organization_id = '${ACME_ID}'::uuid;` para manter o passo 7 (estado vazio) determinístico entre execuções;
   - adicionar um passo de reprodução após o passo 7 de `/dms`: com Alice autenticada, abrir conversa com Bob (selecionar membro, "Abrir"), digitar um rascunho único no `textarea` (label `t['dms.placeholder']`), abrir conversa com Carol pelo seletor de membro e verificar que o composer está vazio e o botão de envio desabilitado; em seguida clicar na conversa de Bob, digitar outro rascunho e clicar na conversa de Carol para cobrir `selectConversation`;
   - capturar evidência visual (`16-dms-draft-reset.png`) quando `E2E_SCREENSHOT_DIR` estiver definido.

## Abordagem do helper

Centralizar a condição em uma função evita divergência entre os três caminhos e documenta a regra "limpar só quando muda". A comparação usa o id atual **antes** da atribuição — em `selectConversation` o early return já garante a diferença; em `openConversation` e `refresh` a comparação precisa ser explícita porque a atribuição pode resolver para o mesmo id. O helper não toca em `sendError`, `messages` ou `isLoadingMessages`; essas responsabilidades continuam nas funções existentes.

## Ordem de execução

T001 (reset condicional nos três caminhos) → T002 (reprodução e2e + limpeza de DMs) → T003 (evidência) → T004 (validate/release) → T005 (ACR).

## Comandos

- `cd apps/frontend && bun run check`
- `bun run lint`
- `bun run test:unit -- --run --project server`
- `bun run build`
- `CI=1 PGPORT=5432 npx playwright test tests/e2e/seed-flow.e2e.ts` (Postgres 18 limpo + API + preview pelo webServer)
- `python3 scripts/ci/check_gate_integrity.py`

## Riscos

- **Limpeza na montagem inicial**: `refresh` roda no `onMount`; limpar `draft` incondicionalmente apagaria um valor restaurado por HMR/navegação. Mitigação: comparar o próximo id com o atual e só limpar em mudança real.
- **Mesma conversa**: clique repetido e `openConversation` idempotente para a conversa atual não podem zerar o texto (FR-004). Mitigação: guard de id igual em `selectConversation` e comparação explícita em `openConversation`.
- **Falha de envio**: mover a limpeza para `finally` ou limpar antes do `sendDmMessage` descartaria o texto em erro. Mitigação: nenhuma alteração no fluxo de `sendMessage`.
- **Corrida de envio**: se a conversa mudar durante o envio, a resposta antiga não deve limpar o rascunho da conversa nova; o código atual já retorna cedo quando `selectedConversationId !== conversationId`.
- **E2E residual**: conversas/mensagens criadas no teste persistem no Postgres isolado e quebrariam a assertion de lista vazia em reexecuções. Mitigação: limpeza de `dm_messages`/`dm_conversations` no início do teste, antes do primeiro `goto`.
- **Papéis no seed**: Alice, Bob e Carol pertencem à org Acme; o seletor de membro exclui a própria usuária e expõe os dois pares, suficiente para duas conversas.

## Fora de escopo

Rascunhos por conversa, persistência de rascunho, aviso/undo de descarte, backend/API/migration, realtime, anexos, i18n e redesign do composer.
