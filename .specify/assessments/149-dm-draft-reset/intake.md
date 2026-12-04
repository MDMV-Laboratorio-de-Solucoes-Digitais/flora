# Intake - 149: Limpar rascunho ao trocar de conversa em DMs

- **Slug**: `149-dm-draft-reset` · **Criado**: 2026-12-03 · **Classificação**: `CORRECAO`
- **Bug report (como capturado)**: "o texto digitado no composer de `/dms` continua ao trocar de conversa; dá para enviar para a pessoa errada".
- **Reformulada**: limpar o estado `draft` sempre que a conversa selecionada mudar — por clique na lista (`selectConversation`), por abertura de nova conversa (`openConversation`) ou pela auto-seleção após recarregar/atualizar (`refresh`) — preservando o rascunho quando a conversa não muda e quando o envio falha.
- **Origem**: `apps/frontend/src/routes/(app)/dms/+page.svelte` mantém `draft` como estado único do composer (linha 26) e o usa no `sendMessage` (linhas 152-181), mas nenhum dos caminhos que trocam `selectedConversationId` (linhas 97-150) o reinicia.
- **Contexto/consumidor**: membro autenticado de uma organização que conversa com vários pares em 1:1. O composer é único para todas as conversas; o rascunho de A permanece visível e enviável em B.
- **Evidência de código**: `dms/+page.svelte:114-145` (`selectConversation`/`openConversation`) e `153-175` (`sendMessage`, que só limpa `draft` após envio bem-sucedido); `refresh` em `97-112` auto-seleciona `conversations[0]` sem tocar no rascunho.
- **Aberto**: nenhum bloqueio. A correção é exclusivamente de frontend; nenhuma resposta de API depende do rascunho.
