# Research - 149: Limpar rascunho ao trocar de conversa em DMs

- **Pesquisa externa**: não necessária. O defeito é de estado local em Svelte 5 e a correção reusa padrões já presentes na própria página; nenhuma decisão depende de documentação externa, biblioteca nova ou contrato de serviço.

## Evidência local

- **Estado do composer**: `apps/frontend/src/routes/(app)/dms/+page.svelte:26` declara `let draft = $state('')`, único para todas as conversas. O `<textarea>` em `dms/+page.svelte:347-354` faz `bind:value={draft}` e é desabilitado apenas quando não há conversa ou durante o envio.
- **Troca por clique**: `dms/+page.svelte:114-119` — `selectConversation` retorna cedo se `id === selectedConversationId`, depois atribui `selectedConversationId`, limpa `sendError` e carrega mensagens. Não toca em `draft`.
- **Abertura de conversa**: `dms/+page.svelte:121-150` — `openConversation` chama `openDm(selectedMemberId)`, insere/atualiza o item na lista, atribui `selectedConversationId = opened.id`, limpa `selectedMemberId` e `sendError`, e carrega mensagens. Não toca em `draft`, inclusive quando abre conversa já existente diferente da atual.
- **Auto-seleção no refresh**: `dms/+page.svelte:97-112` — se a conversa selecionada sumiu da lista, `selectedConversationId = conversations[0]?.id ?? ''` e carrega mensagens. Não toca em `draft`; é o caminho citado no intake como terceiro gatilho.
- **Envio**: `dms/+page.svelte:153-175` (função completa em `152-181`) — `sendMessage` captura `conversationId` e `content` no início, e só faz `draft = ''` após `sendDmMessage` bem-sucedido (linha 174). Em erro, o rascunho permanece — comportamento correto a preservar (FR-004).
- **Guarda de corrida no envio**: linhas 170-175 — se a conversa mudou durante o envio, a mensagem não é anexada à thread atual; a limpeza de rascunho também não deve ocorrer nesse caminho, pois o rascunho pertence à conversa nova.
- **Chamadas que trocam de conversa**: apenas as três funções acima atribuem `selectedConversationId`; não há rota por query string, deep link ou store externa que selecione conversa.
- **Sem backend**: `listDms`, `openDm`, `listDmMessages` e `sendDmMessage` (`apps/frontend/src/lib/api/dms.ts`) não recebem nem devolvem rascunho. Nenhum handler em `flora-api/src/routes/dms.rs` participa do estado do composer. Nenhuma migration ou contrato é afetado.
- **Cobertura e2e existente**: `apps/frontend/tests/e2e/seed-flow.e2e.ts:445-453` verifica `/dms` direto no estado vazio do seed; não cria conversas nem digita rascunho. O seed (`dev-seed.sql`) tem Alice (autora), Bob e Carol na org Acme, permitindo duas conversas distintas sem novo fixture de backend.
- **Persistência e2e**: como o smoke reusa o Postgres isolado entre passos e execuções, criar DMs no teste exige limpeza determinística de `dm_messages`/`dm_conversations` da org Acme no início do teste, senão a assertion de lista vazia do passo 7 quebra em reexecuções.
- **Versão**: `.specify/releases/148-dms-navigation/release.md:3` registra `0.26.4 -> 0.26.5`; o próximo patch é `0.26.6`.

## Alternativas

1. **Limpar o rascunho em toda troca de conversa** — menor superfície, um helper e três chamadas; elimina o risco de envio cruzado. **Escolhida**.
2. **Mapa de rascunhos por conversa** — preserva texto por par, mas exige estado adicional, higiene de memória e decisão de UX (o que fazer ao apagar/fechar conversa); escopo muito maior que o defeito.
3. **Não fazer** — mantém o risco de o usuário enviar para o par errado, com perda de confiança e possível vazamento de conteúdo.

## Riscos técnicos

- **Limpeza na montagem**: limpar `draft` incondicionalmente em `refresh` apagaria um rascunho restaurado por HMR/navegação; mitigado por só limpar quando a conversa efetivamente muda.
- **Abertura da mesma conversa**: `openConversation` pode resolver para a conversa já selecionada (`openDm` idempotente); limpar sempre nesse caso violaria FR-004. Mitigado comparando `opened.id` com o id atual.
- **Falha de envio**: a limpeza não pode ser movida para o `finally` nem para o `catch` de `sendMessage`; o rascunho deve sobreviver ao erro.
- **E2E instável por estado residual**: conversas/mensagens criadas no teste persistem no banco isolado; mitigado pela limpeza de `dm_messages`/`dm_conversations` no início do teste.
