# Analyze - 152: Total de não lidos na navegação

- **Data**: 2026-12-04 · **Modo**: read-only (análise de artefatos; nenhum gate/código executado)
- **Fonte**: `specs/152-dm-nav-unread/spec.md` × `plan.md` × `tasks.md` × assessment.

## Matriz de consistência

| FR | User story | Tarefas | Verificação |
|---|---|---|---|
| FR-001 (endpoint `GET /unread-count`, auth+org, `{unread_count}`, soma do par pós-leitura) | US1, US3 | T001, T002 | `db_dm_total_unread_counts_peer_messages_only`, e2e selo |
| FR-002 (query agregada no repositório, cast `bigint`, sem migration) | US1, US3 | T001 | Contratos DB + revisão de schema |
| FR-003 (rota estática antes de `/{conversation_id}`, DTO mínimo) | US1, US3 | T002 | Contrato `GET` + inspeção do router |
| FR-004 (`DmUnreadStore` com `count`/`refresh`/`setFromConversations`, sequência, falha não fatal) | US1, US2 | T004, T005 | `check`/`build` + e2e |
| FR-005 (selo acessível aberto/recolhido, fetch no mount/contexto) | US1 | T004 | e2e selo em `/tasks` + axe |
| FR-006 (sincronização em `/dms` após refresh/read/open, sem `sendMessage`) | US2 | T005 | e2e selo → clique → ausência → reload |
| FR-007 (`dms.unreadCountTotal`) | US1, US2 | T004 | `check`/e2e `getByLabel` |
| FR-008 (2 contratos, pisos 19/120, e2e, sem realtime) | US1, US2, US3 | T003, T005, T006 | 19/19 contratos + gate 120 + e2e |

- **Órfãos**: 0. T006 é evidência/governança e não introduz requisito novo.
- **Conflitos**: 0. A spec não pede nada que o plan não cubra; o plan não antecipa requisito fora da spec.
- **Ambiguidades**: 0 após fixar (a) total = soma de mensagens do par após `last_read_at` em todas as conversas, (b) `NULL` conta todas, (c) `0` sem conversas/mensagens do par, (d) rota estática antes das dinâmicas, (e) store único compartilhado e atualizado pela página, (f) falha não fatal.

## Findings (read-only)

1. **`SUM(bigint)` retorna `numeric`**: a query agregada precisa de `::bigint` externo; sem isso, `query_scalar::<_, i64>` falha em runtime. O plan fixa o cast e T001 o aceita explicitamente. Nenhum achado bloqueante.
2. **Predicado duplicado**: o total repete a subconsulta da listagem. O plan mantém a mesma estrutura (`sender_id = par`, `organization_id`, `created_at > last_read_at`) e cobre com contrato; extrair SQL compartilhado não é necessário para duas ocorrências. Achado não bloqueante de manutenção.
3. **Rota estática**: não existe rota nua `/{conversation_id}` hoje, mas o plan registra `/unread-count` antes das rotas dinâmicas para documentar a precedência e evitar regressão futura. Achado coberto.
4. **Corrida no store**: um `refresh` iniciado no mount pode resolver após `setFromConversations` da página. O plan usa uma sequência interna que invalida respostas antigas; `clear` também invalida. Achado coberto.
5. **Selo recolhido e acessibilidade**: o botão recolhido tem `aria-label` próprio; o total é incluído no nome do botão e o selo tem `aria-label` próprio. O e2e usa correspondência exata para não colidir com o texto entre parênteses. Achado coberto.
6. **Duas chamadas no layout**: buscar em `onMount` e no `$effect` duplicaria a requisição. O plan usa somente o `$effect` de contexto existente, que roda no mount e nas trocas. Achado coberto.
7. **Falha não fatal**: o store captura erro e o layout registra `warn`; a página preserva a contagem em `markDmRead` com `catch`. Achado coberto.
8. **Sem migration**: a entrega é somente leitura sobre o schema de 151; qualquer `ALTER`/índice seria escopo indevido. O plan e os contratos não preveem schema novo. Achado coberto.
9. **Pisos e lockstep**: 2 contratos novos, `rust.yml` e `FLOORS` mudam juntos; `AGENTS.md` e `README.md` acompanham. O total dinâmico passa de 118 para 120. Achado coberto.
10. **E2E fora de `/dms`**: um reload em `/tasks` prova o selo sem abrir a tela; o passo mantém a espera de 61 s e a limpeza de `dm_*` para determinismo. Achado coberto.

## Guardas de tenancy e autorização

- `organization_id` vem de `require_org` e entra na query do total; não há parâmetro de organização/usuário vindo do cliente.
- A cláusula `(participant_a = $2 OR participant_b = $2)` restringe a soma às conversas do ator.
- A rota é somente leitura; não há mutação, ordem `403`/`404` ou escrita a proteger.
- A listagem existente (`GET /dms`) permanece inalterada; o total não expõe conversas, apenas um inteiro agregado.

## Schema

- Nenhuma migration, coluna, tabela, índice ou política de RLS.
- `participant_*_last_read_at` e `idx_dm_messages_conversation_created` vêm de 151 e são reutilizados.
- `created_at` da mensagem (não `updated_at`) define não lida; editar uma mensagem não a reabre.

## Gate e lockstep

- `rust.yml` e `FLOORS["dms"]` passam de 17 para 19; o total dinâmico passa de 118 para 120.
- O oráculo descobre os testes ignorados por prefixo `contract::dms::db_`; os 2 nomes propostos começam com `db_` e caem no filtro.
- `AGENTS.md` e `README.md` devem acompanhar para não documentarem 118 enquanto o gate relata 120.
- Nenhum piso de `auth`, `messaging`, `websocket`, `search`, `notifications`, `files`, `tasks`, `workspace`, `rbac`, `bootstrap` ou `hitl` muda.

## Frontend e acessibilidade

- O store é a única fonte do total na sidebar; a página sincroniza com os dados que já carregou, sem segunda requisição.
- O selo exibe o número e `aria-label` derivado de `dms.unreadCountTotal`; no modo recolhido, o botão inclui o total no nome acessível.
- O selo só é renderizado quando `count > 0`; uma leitura bem-sucedida reduz o total e remove o selo.
- `refresh` da página não marca leitura (comportamento de 151 preservado); `markConversationRead` só zera após o `204`.
- Nenhuma mensagem própria é contabilizada; `sendMessage` não mexe no total.

## Riscos residuais planejados

- Sem realtime/polling, o total pode ficar defasado até o próximo carregamento ou leitura; aceito como não-objetivo.
- O total é agregado por ator, não por conversa; não substitui o selo por conversa de 151.
- A query cresce com o número de conversas; para DMs 1:1 e o índice existente, o custo é aceitável.
- Falha de rede deixa o último valor conhecido; não há retry automático nem banner.
- O e2e depende de fixture SQL e de um reload adicional; o helper `runSql` e a limpeza já existem.

## Veredito

**PASS (planejamento)** — requisitos completos e testáveis, sem conflito, sem migration e com contrato REST mínimo. A implementação e os gates permanecem pendentes (T001..T006); `validate.md` será preenchido por T006.
