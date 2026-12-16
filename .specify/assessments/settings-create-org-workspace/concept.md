# Concept: Criar Organização/Workspace em Settings não dá retorno

## Options

### Option A — smallest thing: contrato correto + erro visível

Comportamento observável: no cartão de organização, "Criar" envia nome e slug (slug derivado do nome, editável, como no fluxo canônico) e, em qualquer falha, mostra a mensagem traduzida do backend; no cartão de workspace, qualquer falha dobra a mensagem traduzida ao lado do formulário. Sem mudanças de layout além de uma linha de mensagem.

- Appetite: `small` (budget, not an estimate).
- Trade-offs: resolve o silêncio e o 422 da organização; o sucesso do workspace continua discreto (só o campo limpa).
- Rabbit holes: normalização de slug (acentos/colisão), mapeamento de mensagens por status.
- O que a derruba: se o backend do workspace exigir mudança de contrato (não há evidência).

### Option B — A + estado de sucesso explícito e lista atualizada

Além de A: mensagem de sucesso para workspace e refresh da lista de workspaces (ou aviso de recarregar); campo de organização limpa após criar; botões desabilitados com nome vazio. Promessa observável: todo clique termina em sucesso visível ou erro visível.

- Appetite: `small`/`medium` na fronteira (`small` se a lista já é reativa; `medium` se exigir store novo).
- Trade-offs: mais superfície de teste; toca mais arquivos.
- Rabbit holes: sincronização de store de workspace.
- O que a derruba: se não existir lista/estado de workspaces compartilhado, B vira refactor maior que o problema.

### Option C — do nothing

Nenhum código. O usuário continua relatando "não fez nada"; a organização segue 100% rejeitada na UI.

- Appetite: `small` (zero).
- O que a derruba: C-10 (`[INF]` sobre fatos [EV]) e a existência de consumidor real.

## Recommendation

**Recommended option: B** (A é o subconjunto obrigatório; o incremento de sucesso explícito do workspace entra se a lista for barata de atualizar no specify — `Assumptions to Validate` #2). B nunca é "none": entrega os dois estados observáveis pedidos no problema.

## Out of Scope (for the recommended option)

- Unificar os fluxos de criação com `select-org` (refactor) e mexer no RBAC.
- Mudanças no contrato da API.
- Redesenho visual da tela.

## Assumptions to Validate

1. O 422 da organização é a causa do "nada" dela (C-1..C-3) — validar com teste que reproduz o corpo atual contra o handler.
2. A lista/estado de workspaces na tela é barata de atualizar (senão cair para A).
3. A causa do workspace aparece com o erro visível (NC-1) — o fix de feedback é o que a torna diagnosticável.
