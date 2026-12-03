# Problem - 148: Mensagens diretas na navegação autenticada

- **Slug**: `148-dms-navigation` · **Criado**: 2026-12-03

## Usuários e stakeholders

- **Primário**: membro autenticado de uma organização que usa o shell diário (Canais, Tarefas, Arquivos, Notificações).
- **Secundário**: time de produto/QA, que sustenta a descoberta da funcionalidade e a regressão de acessibilidade.

## Dor

A rota `/dms` está implementada e funcional, mas não aparece em nenhum caminho de navegação. O usuário só a alcança se souber a URL. Efeitos:

- descoberta zero: a entrega do ciclo 146 fica invisível para quem não lê changelog;
- inconsistência de shell: quatro módulos têm entrada na sidebar, o quinto não;
- suporte/onboarding precisam ensinar uma URL, não um item de menu.

## Baseline

- `apps/frontend/src/routes/(app)/+layout.svelte:154-196`: sidebar expandida/colapsada com Canais, Tarefas, Arquivos e Notificações; nenhum item aponta para `/dms`.
- `apps/frontend/src/lib/i18n/pt-BR.ts:79` já define `'nav.directMessages': 'Mensagens diretas'`, sem consumo.
- `apps/frontend/tests/e2e/seed-flow.e2e.ts:85-96` cobre `/tasks` e `/channels` (título, heading, axe), mas não visita `/dms`.

## Custo da inação

- funcionalidade P0 do ciclo 146 permanece não descobrível;
- toda nova tela precisará de URL manual e o padrão de navegação segue incompleto;
- o smoke não protege a rota contra regressão de navegação/acessibilidade.

## Métricas de sucesso

- item "Mensagens diretas" visível com rótulo na sidebar expandida e com nome acessível na colapsada;
- clique leva a `/dms` e o heading de nível 1 da tela aparece;
- smoke e2e visita `/dms` e axe não registra achados novos;
- zero mudança em backend, guards de autenticação ou itens existentes.

## Não-objetivos

- realtime/WebSocket, contagem de não lidos, edição/exclusão de DMs;
- alterar a tela `/dms`, a API ou o contrato REST;
- novo mecanismo de navegação (command palette, menu mobile dedicado);
- redesign do shell ou da sidebar.
