# Problem Definition: Visibilidade operacional da fábrica no Flora

- **Slug**: `flora-factory-jobs-monitor`
- **Created**: 2026-12-19
- **Inputs used**: `intake.md`, `research.md`, `sources/{flora-frontend,factory-state,visualization,ops-ux}.md`, mensagem do operador de 2026-12-19.

## Problem

O operador da fábrica não tem um lugar único e confiável para ver o que está
sendo produzido e o que exige decisão humana: o estado está espalhado entre a
fila SQLite, o ledger, PRs/CI no Forgejo, validações, releases e registros de
mídia. Sem isso, ele precisa alternar entre CLI, relatório matinal e páginas de
PR, e corre o risco de aprovar algo incompleto ou de deixar passar um item que
só ele pode destravar.

A pergunta central não é "como desenhar uma tela", e sim: **dado o estado
fragmentado e sensível da fábrica, qual é a menor superfície que permita a um
operador autorizado decidir com confiança o que fazer em seguida?**

## Affected Users & Stakeholders

- **Primário**: o SWE/operador da fábrica (hoje 1 humano) que aprova, destrava e
  entrega itens.
- **Secundário**: agentes que produzem PRs e esperam aprovação; membros de
  organização do Flora, se a tela for multiusuário (NC-3).
- **Segurança/privacidade**: dados internos da fábrica (notas, erros, caminhos,
  PRs) e tokens/segredos que nunca podem chegar à UI, log ou cliente.

## Evidence of the Problem

- Estado dos jobs existe em `jobs.db` (`queued|claimed|done|failed|needs_human`),
  mas "parado para aprovação", "atenção do SWE" e "pronto para entrega" não têm
  fonte única: derivam de Forgejo + validações/releases/mídia/ACR. `[NV]` (fonte: sources/factory-state.md)
- O Flora não possui domínio de jobs da fábrica; a integração Flora↔Autonoma é
  proibida por contrato e o bridge `autonoma-plugin` não tem servidor nem
  persistência. `[NV]` (`sources/flora-frontend.md`, `specs/181-versioned-adapter`, `specs/182-http-transport`, `specs/183-principal-scopes`)
- Já existem workarounds: morning report, `factory_health_server.py`
  (`/status`, `/dashboard`, `/jobs`), CLI da fila e PRs no Forgejo. `[NV]` (fonte: sources/factory-state.md)
- O "ESTADO FINAL ACEITÁVEL" de aprovação (trabalho 100%, imagens ou `N/A`
  explícito, identidade MDMV, PR babysitted GREEN) não está codificado em nenhum
  campo consultável. `[NV]` (mensagem do operador + sources/factory-state.md)

## Goals

1. Tornar as quatro filas legíveis num só lugar: em andamento, parados para
   aprovação, demandando atenção do SWE, prontos para entrega.
2. Distinguir com clareza "esperando terceiros" de "precisa de você agora" e de
   "pronto para entregar", ordenando por risco → idade → bloqueio.
3. Fazer cada item auditável: fonte do dado, timestamp, dono e link para
   PR/run/validação.
4. Codificar o checklist de aprovação do "ESTADO FINAL ACEITÁVEL" de forma
   verificável, nunca por prosa.
5. Permitir trocar de formato de leitura (mínimo: tabela e quadro) sem perder
   filtros/estado.
6. Expor somente o mínimo necessário a quem tem autorização, com negação
   server-side.

## Non-Goals

- Substituir Forgejo, a fila da fábrica ou o fluxo SDD.
- Alterar jobs, aprovar ou mesclar pela tela nesta primeira fatia.
- Expor notas cruas, `last_error`, caminhos internos, tokens ou segredos.
- Construir uma plataforma geral de observabilidade.
- Implementar a integração cross-repo neste ciclo de assess.
- Resolver F-05/F-07 do `autonoma-plugin`.

## Success Metrics

- O operador responde "o que precisa de mim", "o que está travado" e "o que está
  pronto" sem sair do Flora e sem CLI (meta: < 1 min de triagem).
- 100% dos itens exibidos têm `source`, timestamp e link verificável; nenhum
  estado desconhecido é pintado de verde.
- 0 aprovações possíveis sem o checklist completo (ou `N/A` explícito de UI/UX).
- 0 dados sensíveis ou de outra organização visíveis a usuário não autorizado.
- WCAG 2.2 AA no Fluxo testado com axe (padrão do Flora).
- Derivação das filas coberta por fixtures determinísticas; mudança de regra
  exige teste que a trave.

## Cost of Inaction

- Triagem manual e troca de contexto contínua para 1 operador.
- Risco de aprovar item incompleto (mídia, CI, ACR) ou de esquecer um item que só
  o SWE destrava.
- Mais uma rodada de ferramentas parciais (morning report/CLI) sem uma visão
  compartilhada quando o time crescer.

## Constraints (named)

- **Contrato cross-repo**: Flora↔Autonoma proibido; ponte só via
  `autonoma-plugin`, que não carrega estado. Caminho de dados exato `[NV]`.
- **Leitura da fábrica**: `mode=ro` + `query_only`; nunca reutilizar
  `job_queue.connect()`; não checkpointar WAL; não despejar campos sensíveis.
- **Flora**: SvelteKit/adapter-node, Svelte 5 runes, `ApiClient` com Bearer,
  `PermissionStore`, `WsClient`; sem SSR/load functions hoje.
- **Governança**: Tier 4 para merge em `main`, deploy, envio externo e mudança de
  policy/proteção; evidência `[EV]/[NV]/[INF]`; PR didático com mídia.
- **Acessibilidade**: WCAG 2.2 AA.
- **Escopo desta fase**: assess até `decision.md`; nenhuma implementação.

## What "ready" looks like (observable)

Um operador autorizado abre o Flora, escolhe a visão, e vê cada item com estado
derivado, idade, dono, link e checklist; um item só aparece como "pronto para
entrega" quando todos os critérios verificáveis estão satisfeitos ou `N/A`
explícito; um usuário sem autorização não recebe dado algum da fábrica.
