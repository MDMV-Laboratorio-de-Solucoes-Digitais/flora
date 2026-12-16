# Problem Definition: Criar Organização/Workspace em Settings não dá retorno

**Inputs used**: `intake.md`, `research.md` (claims C-1..C-11), captura de tela do operador.

## Problem Statement

Na tela de configurações, clicar "Criar" nos formulários de organização e de workspace não produz nenhum retorno perceptível: para a organização o pedido é sempre rejeitado (o corpo enviado não atende ao contrato do endpoint), e para ambos os formulários qualquer falha é descartada sem mensagem ao usuário. O usuário não consegue distinguir "criado" de "rejeitado" de "quebrado".

## Affected Users & Stakeholders

- Membros de organização com permissão de criação (usuária `qa-staging` observada em staging).
- Admins que provisionam workspaces/orgs pela UI.
- Suporte/operadores: recebem relatos "não fez nada" sem informação diagnóstica.

## Goals

- Todo clique em "Criar" termina em um de dois estados observáveis: mensagem de sucesso com o recurso criado, ou mensagem de erro traduzida (PT-BR) com a causa que o backend devolveu.
- O pedido de organização enviado pela tela passa a atender ao contrato do endpoint (nome + identificador de slug), como o fluxo canônico do produto já faz.
- Cobertura de teste para o comportamento novo.

## Non-Goals

- Redesenho da tela de configurações ou unificação dos fluxos de criação.
- Mudar o contrato da API ou relaxar validação do backend.
- Mudar papéis/permissões do RBAC.

## Success Metrics

- Teste de componente: clique gera POST com `{name, slug}` e, em erro 422/403, a mensagem traduzida aparece; em sucesso, mensagem e estado atualizados.
- Nenhuma regressão: `svelte-check` 0/0, lint OK, suíte server verde.

## Cost of Inaction

A criação de organização pela UI permanece impossível (100% de rejeição) e os dois formulários continuam engolindo erros (`[INF]` sobre C-1..C-4), perpetuando relatos sem diagnóstico e trabalho manual pelo admin.

## Constraints

- Regras do repo (delegated ao `AGENTS.md` do TARGET): Svelte 5 runes, PT-BR via `t[...]`, `ApiClient`/`apiErrorMessage` como camadas existentes, sem `allow` novo.

## Open Questions

- NC-1/NC-3: causa da falha do workspace (sessão/papel/validação) `[NV]` — validar no specify com sessão org-scoped.

## "Done" Looks Like

Em staging, como membro com permissão: criar organização → aparece mensagem com o nome; criar workspace → mensagem e campo limpo; forçar erro (nome vazio que o backend recuse ou papel sem permissão) → mensagem traduzida ao lado do formulário, nunca silêncio.
