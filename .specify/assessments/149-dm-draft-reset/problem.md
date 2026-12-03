# Problem - 149: Limpar rascunho ao trocar de conversa em DMs

- **Slug**: `149-dm-draft-reset` · **Criado**: 2026-12-03

## Usuários e stakeholders

- **Primário**: membro autenticado de uma organização que usa DMs 1:1 com mais de um par.
- **Secundário**: time de produto/QA e suporte, que respondem por vazamento acidental de conteúdo e confusão no fluxo de mensagens.

## Dor

O composer de `/dms` tem um único estado `draft`, compartilhado entre todas as conversas. Ao digitar uma mensagem para o par A e trocar para o par B — por clique na lista, por "Abrir" uma nova conversa ou pela auto-seleção do refresh — o texto de A continua no campo de B, habilitado para envio. Efeitos:

- **misdirecionamento**: o usuário pode enviar a B uma mensagem escrita para A sem perceber;
- **vazamento de conteúdo**: rascunhos podem conter informação sensível destinada a outro colega;
- **perda silenciosa**: ao perceber a troca, o usuário não tem como recuperar o texto de A, pois o campo não é por conversa;
- **inconsistência de UX**: o cabeçalho e a thread mudam, mas o composer parece não pertencer à conversa exibida.

## Baseline

- `apps/frontend/src/routes/(app)/dms/+page.svelte:26`: `draft` único para toda a tela.
- `dms/+page.svelte:114-119`: `selectConversation` troca `selectedConversationId` sem limpar `draft`.
- `dms/+page.svelte:121-150`: `openConversation` troca `selectedConversationId` sem limpar `draft`.
- `dms/+page.svelte:97-112`: `refresh` auto-seleciona `conversations[0]` sem limpar `draft`.
- `dms/+page.svelte:152-181`: `sendMessage` só limpa `draft` após sucesso; falhas preservam o texto (correto).
- Nenhum teste e2e cria conversa ou digita rascunho em `/dms`; o smoke cobre apenas o estado vazio (`seed-flow.e2e.ts:445-453`).

## Custo da inação

- risco contínuo de mensagem enviada ao par errado, com impacto de confiança e privacidade;
- suporte sem reprodução automatizada para diagnosticar relatos de "mensagem foi para a pessoa errada";
- o defeito permanece invisível para os gates atuais, pois nenhum teste exercita troca de conversa com rascunho.

## Métricas de sucesso

- trocar de conversa em qualquer um dos três caminhos resulta em composer vazio;
- a mesma conversa (clique repetido, reabertura ou refresh que mantém a seleção) preserva o rascunho;
- falha de envio preserva o rascunho para nova tentativa;
- e2e reproduz "digitar em A → trocar para B → campo vazio" e fecha sem regressão;
- zero mudança de backend, API, migration ou dados.

## Não-objetivos

- rascunhos por conversa (mapa/estado persistente por par);
- persistir rascunho em `localStorage`, banco ou entre sessões;
- alterar o contrato REST de DMs, o schema ou qualquer arquivo Rust;
- redesenhar o composer, adicionar confirmação de descarte ou aviso de rascunho perdido.
