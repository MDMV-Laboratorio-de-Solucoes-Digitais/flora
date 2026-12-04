# Problem - 152: Total de não lidos na navegação

- **Slug**: `152-dm-nav-unread` · **Criado**: 2026-12-04

## Usuários e stakeholders

- **Primário**: membro autenticado que usa DMs 1:1 e navega por canais, tarefas ou arquivos; precisa perceber mensagens novas sem abrir `/dms`.
- **Secundário**: o par que envia a mensagem e espera ser percebido; suporte, que recebe relatos de "não vi a DM".
- **Terciário**: time de plataforma, responsável por contrato REST, tenancy, store compartilhada, acessibilidade e pisos de gate em lockstep.

## Dor

O ciclo 151 tornou visível **quais** conversas têm mensagens novas, mas apenas dentro de `/dms`. Fora dessa rota, nada indica que existem DMs não lidas:

- **descoberta depende de abrir a tela**: um membro que passa o dia em `/channels` ou `/tasks` não recebe nenhum sinal na navegação;
- **inconsistência com notificações**: a sidebar já mostra contador de notificações não lidas; DMs, o canal mais privado, não têm contador global;
- **duplicação de esforço**: cada consumidor que quisesse o total precisaria baixar `GET /dms` e somar `unread_count` no cliente, repetindo a regra de contagem;
- **estado fragmentado**: a página `/dms` zera o selo local após `markConversationRead`, mas esse estado não alcança a sidebar.

## Baseline

- `flora-api/src/routes/dms.rs:237-252`: o router não tem rota de total; só listagem, mensagens, leitura e edição/exclusão.
- `flora-core/src/repositories/dm_repository.rs:167-219`: `list_for_user_in_tx` calcula `unread_count` por conversa, mas não há agregação para o ator.
- `flora-core/src/models/dm.rs:32-53`: `DmConversationSummary.unread_count` existe por conversa; não há DTO de total.
- `apps/frontend/src/lib/api/dms.ts:99-110`: `listDms`/`openDm` existem; não há `fetchDmUnreadCount`.
- `apps/frontend/src/lib/state/`: há stores para autenticação, arquivos, membros, mensagens, notificações, papéis, tarefas e tema; não há store de DMs não lidas.
- `apps/frontend/src/routes/(app)/+layout.svelte:183-191`: o item de DMs não renderiza selo; o de notificações (`:192-210`) já renderiza `Badge` e `aria-label` recolhido.
- `apps/frontend/src/routes/(app)/dms/+page.svelte:232-296`: `refresh`/`markConversationRead` só atualizam `conversations` locais.
- `flora-tests/src/contract/dms.rs`: 17 contratos cobrem DMs e a contagem por conversa; nenhum cobre o total agregado.
- `.github/workflows/rust.yml:113`, `scripts/ci/check_gate_integrity.py:45`, `AGENTS.md:143`, `README.md:72`: pisos atuais `dms 17`/`118`.

## Custo da inação

- mensagens novas continuam invisíveis fora de `/dms`, com atraso de descoberta;
- a sidebar permanece inconsistente entre notificações e DMs;
- qualquer consumidor futuro do total (badge, título, push) reimplementaria a soma e a semântica de leitura;
- o ciclo 151 entrega um estado de leitura que não é aproveitado na navegação, reduzindo o retorno da fatia anterior.

## Métricas de sucesso

- `GET /api/v1/dms/unread-count` devolve a soma exata das mensagens do par após o `last_read_at` do ator em todas as conversas da organização; `0` quando não há conversas, não há mensagens do par ou tudo foi lido;
- mensagens do próprio ator nunca entram na soma; `last_read_at` nulo conta todas as mensagens do par;
- o total é escopado por sessão e organização: outro ator e outra organização não influenciam a resposta;
- o layout mostra o total na sidebar em `/dms` e fora dela, aberto ou recolhido, com rótulo acessível;
- abrir uma conversa (`markConversationRead`) reduz o total imediatamente; reload após a leitura mostra o total persistido (inclusive zero, sem selo);
- falha da API de total ou da marcação não impede a navegação nem a leitura das mensagens;
- 2 contratos DB novos fecham o piso `dms 19` e o total `120`; o e2e observa o selo `1` na sidebar, a ausência após o clique e a persistência após reload;
- zero migration, zero realtime, zero dependência nova e zero regressão nos gates de frontend.

## Não-objetivos

- realtime/WebSocket, polling, push/e-mail ou som;
- badge por conversa (já entregue em 151), recibo de leitura visível ao par, "digitando…" ou presença;
- anexos, DMs em grupo, threads, mute/silenciar, arquivamento ou ordenação por não lidas;
- alterar RBAC, o contrato de listagem de DMs, o contrato de mensagens ou o schema;
- redesenhar a sidebar ou a tela de DMs além do selo no item de navegação.
