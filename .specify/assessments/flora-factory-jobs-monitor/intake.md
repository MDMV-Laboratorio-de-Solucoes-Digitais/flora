# Intake — flora-factory-jobs-monitor

- **Data**: 2026-12-19
- **Slug**: `flora-factory-jobs-monitor`
- **Branch/worktree**: `dev` (checkout principal); sem branch própria nesta fase.
- **Âncora**: `ROADMAP.md`/`OBJETIVO.md` deste repo + `README.md` ("Estado").
- **Origem**: proposta do operador nesta sessão, intitulada "Tela de interação
  flora / autonoma-flora-plugin-bridge / mdmv-dark-factory".

## Demanda

Exibir no **Flora Workspace**, de forma visual e alternável entre formatos ou
metodologias que facilitem esse tipo de leitura, o que está sendo produzido na
**MDMV Dark Factory**, com quatro filas:

1. **Jobs em andamento.**
2. **Jobs parados para aprovação** — só liberáveis com 100% do "ESTADO FINAL
   ACEITÁVEL": trabalho 100% concluído; todas as imagens obrigatórias corretas;
   exceção única e explícita quando não há alteração de UI/UX; identidade visual e
   logo colorida da MDMV em todas as mídias (prévia ampliada no hover é uma ideia
   a avaliar); PR babysitted até o GREEN.
3. **Jobs demandando atenção do SWE.**
4. **Jobs prontos para entrega.**

- **Consumidor nomeado**: o SWE/operador da fábrica, via Flora Workspace.
- **Comportamento observável** (proposto): uma tela com as quatro filas, troca de
  formato de exibição e prévia de mídia; nada implementado nem observado ainda `[NV]`.
- **Mecanismo** (proposto): UI no Flora Workspace lendo o estado da fábrica (fila
  SQLite, ledger, PRs/CI do Forgejo) e possivelmente o bridge `autonoma-plugin`;
  o mecanismo real está em aberto (NC-1).
- **Comando de prova**: ainda não existe para a tela. O gate deste repo continua
  sendo `python3 -m pytest -q`.

## Três vozes

- **Fonte (operador)**: o pedido acima, transcrito sem ampliação. É ideia crua;
  não afirma viabilidade nem desenho.
- **Operador/governança**: fronteiras Tier 4 (nunca merge em `main`, deploy,
  envio externo, mudança de policy/proteção); evidência `[EV]/[NV]/[INF]`; PR
  didático com mídia visual; "ESTADO FINAL ACEITÁVEL" exige PR babysitted até o
  GREEN no `main`.
- **Captura local** `[NV: leitura local sem log de comando reproduzível]`:
  - **Flora Workspace** (`flora/apps/frontend`): SvelteKit + adapter-node, Svelte 5,
    Tailwind v4, rotas em `(app)/{channels,dms,files,notes,notifications,select-org,settings,tasks}`,
    `src/lib/{api,components,state,i18n,types,utils}`, testes vitest + Playwright + axe.
    O Flora tem `AGENTS.md`, `ROADMAP.md` e `OBJETIVO.md` próprios.
  - **MDMV Dark Factory** (`mdmv-dark-factory`): hub de governança da fábrica.
    `scripts/runner/job_queue.py` é fila durável em SQLite com status
    `queued|claimed|done|failed|needs_human`, lease, reaper e journal; convivem
    `ingress_daemon.py`, `job_dispatch.py`, `job_scope_gate.py`, ledger de
    concorrência e gates em `scripts/ci/`.
  - **Bridge** (`autonoma-plugin`, este repo): contrato canônico e adaptador
    inerte; sem servidor, sem persistência e sem estado global — não expõe a fila
    da fábrica (specs 181–183).

## Fora de escopo

Mudar o Flora, a fábrica ou o bridge neste ciclo; deploy; merge em `main`; envio
externo; qualquer implementação antes do `decision.md`.

## Perguntas abertas (NC)

- **NC-1 (C1 research)**: qual é a fonte de dados real e onde a tela roda? Ler
  SQLite/ledger da fábrica direto, API da fábrica, backend do Flora ou o bridge?
  Depende da topologia (mesmo host?), de auth multiusuário e de isolamento.
- **NC-2 (C1 research)**: como derivar as quatro filas de forma verificável?
  `jobs.status` só tem cinco valores; "parado para aprovação", "atenção do SWE" e
  "pronto para entrega" são derivados de PR/CI/ACR/validação/mídia, não de um
  campo único.
- **NC-3 (C3 operador)**: a tela é single-user (SWE) ou multiusuário por
  organização do Flora? Isso muda auth, tenancy e se dados internos da fábrica
  podem ser exibidos.

## Próximo estágio

`research.md` (a definir após NC-1/NC-2), `problem.md`, `concept.md`, `decision.md`.
