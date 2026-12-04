# Concept - 152: Total de não lidos na navegação

- **Slug**: `152-dm-nav-unread` · **Criado**: 2026-12-04

## Opções

1. **Endpoint agregado + store compartilhada (recomendada)**
   - `GET /api/v1/dms/unread-count` responde `{ unread_count: i64 }` com uma única query agregada sobre `dm_conversations`/`dm_messages`, reutilizando as colunas de leitura do ciclo 151.
   - `DmUnreadStore.svelte.ts` guarda `count`, busca o total (`refresh`) e aceita a soma já carregada pela página (`setFromConversations`).
   - O layout busca ao montar/trocar contexto e desenha o selo no item de DMs; `/dms` sincroniza o store após `refresh` e após `markConversationRead`.
   - Custo: um método de repositório, um handler/DTO, dois contratos, um store, uma chave i18n, ajustes de layout/página e um passo e2e. Sem migration e sem dependência nova.
   - Efeito colateral aceito: o total só muda ao carregar a aplicação, ao entrar em `/dms` ou ao marcar leitura; não há atualização ao vivo.

2. **Somar `unread_count` de `GET /dms` no layout**
   - Não cria rota, mas obriga a sidebar a baixar todas as conversas e o payload completo de resumos para exibir um número. Acopla a navegação ao contrato de listagem e cresce com o número de conversas. Rejeitada.

3. **Polling periódico do total no layout**
   - Aproxima de tempo real, mas introduz tráfego constante, temporização instável no e2e e um comportamento que o escopo exclui. Rejeitada.

4. **WebSocket empurrando o total**
   - Resolveria atualização ao vivo, mas exige evento, reconexão e testes de realtime; fora do apetite. Rejeitada.

5. **Contador denormalizado por ator**
   - Reduziria leitura, mas exigiria manter a soma em envio, edição, exclusão e leitura, com risco de divergência e mais escrita. Para DMs 1:1 e o índice existente, a agregação sob demanda é suficiente. Rejeitada.

## Recomendação

Opção 1. É a menor mudança verificável que fecha a lacuna de descoberta sem tocar no schema: uma query agregada com o mesmo predicado já testado em 151, uma rota somente leitura, um store compartilhado e um selo na navegação. A separação entre `refresh` (API) e `setFromConversations` (dados já carregados) evita chamadas duplicadas e mantém o total coerente quando o usuário lê uma conversa. O selo é renderizado nos dois estados da sidebar e tem rótulo acessível derivado de `dms.unreadCountTotal`.

## Escopo e apetite

- **Apetite**: small — um método de repositório, um handler/DTO, 2 contratos, 1 store, 1 chave i18n, layout/página e e2e. Sem migration.
- **In**: `GET /unread-count`; `total_unread_for_user_in_tx`; `DmUnreadStore` com `count`/`refresh`/`setFromConversations`; selo acessível no item de DMs (aberto/recolhido); sincronização em `/dms` após refresh e leitura; `dms.unreadCountTotal`; 2 contratos; pisos `dms 19`/total `120`; e2e do selo total; evidência/validate/release/converge/ACR.
- **Fora de escopo**: realtime, polling, push/e-mail, badge por conversa (já em 151), recibo ao par, anexos, DMs em grupo, mute, arquivamento, mudanças de RBAC e redesign.
- **Trade-offs**: o total é calculado sob demanda e pode ficar defasado até o próximo carregamento/leitura; isso é aceitável para o volume 1:1 e mantém o ciclo sem realtime. A duplicação do predicado entre listagem e total é preferível a uma abstração de SQL compartilhado que aumentaria a superfície sem reduzir risco real.
