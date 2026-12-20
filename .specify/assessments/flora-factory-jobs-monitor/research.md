# Idea Research: Tela Flora para jobs da MDMV Dark Factory

- **Slug**: `flora-factory-jobs-monitor`
- **Created**: 2026-12-19
- **Evidence confidence (overall)**: medium

## Camada por eixo

| Eixo | Pergunta decisória | Responsável | NCs | Selos |
|---|---|---|---|---|
| `flora-frontend` | Onde a tela se encaixa e que restrições o frontend impõe? | subagente explore | NC-1, NC-3 | `[NV]` local, `[INF]`, `[NV]` |
| `factory-state` | Que estado da fábrica existe e o que pode ser lido com segurança? | subagente explore | NC-1, NC-2 | `[NV]` local |
| `visualization` | Que formatos servem a cada pergunta e como trocar de visão? | subagente general (web) | NC-2, hover | web citada |
| `ops-ux` | Que UX torna fila/aprovação/atenção/entrega confiáveis? | subagente general (web) | NC-2, NC-3 | web citada |

Destino das NC: **NC-1** → respondida em parte (caminho server-side é o viável; endpoint exato segue `[NV]`) · **NC-2** → respondida em parte (derivação é necessária; regras exatas seguem `[NV]`) · **NC-3** → segue como decisão do operador (C3), condição do `go`.

## Users & Demand

- Consumidor nomeado: o SWE/operador da fábrica, via Flora Workspace; o pedido é explícito do operador nesta sessão. É vontade declarada, não comportamento observado. — [source: mensagem do operador 2026-12-19 | ASSUMPTION] (confidence: medium)
- Hoje o operador já usa workarounds: `build_morning_report.py`, CLI da fila (`list`/`status`), lista de PRs do Forgejo e `factory_health_server.py` (`/status`, `/dashboard`, `/jobs`). Isso indica necessidade real de leitura consolidada, mas não prova que uma tela nova seja a resposta. — [source: `sources/factory-state.md`] (confidence: high)
- O Flora já tem lista de notificações, Kanban de tasks, filtros e `PermissionStore`; não tem domínio de jobs nem primitivos de tabela/tabs/tooltip. — [source: `sources/flora-frontend.md`] (confidence: high)
- Demanda multiusuário é desconhecida: hoje o consumidor observado é 1 humano (SWE). — [source: `sources/factory-state.md` + ASSUMPTION] (confidence: low)

## Prior Art

- **Interno, fábrica**: `factory_health_server.py` já serve `/status`, `/dashboard` e `/jobs`; `build_morning_report.py` consolida fila, ledger, execução, probes HTTP, PRs e shadow digest; `report_repository_status.py` devolve JSON de filesystem/git; há outbox de mídia (`media_outbox.py`). — [source: `sources/factory-state.md`] (confidence: high)
- **Interno, Flora**: `(app)/notifications/+page.svelte` (lista + empty state + badges), `components/tasks/KanbanBoard.svelte` (drag-and-drop + select acessível), `TaskFilter.svelte`, `WsClient` para tempo real. — [source: `sources/flora-frontend.md`] (confidence: high)
- **Interno, bridge**: `autonoma-plugin` é contrato + adaptador inerte, sem servidor nem persistência; não pode carregar a fila. — [source: `specs/181-versioned-adapter`, `specs/182-http-transport`, `specs/183-principal-scopes` + `AGENTS.md`] (confidence: high)
- **Externo**: GitHub status checks/branch protection, GitLab MR approvals, Linear Inbox/custom views, Jira saved filters; Kanban com WIP; Gantt; DAG; data tables; tooltip vs popover. — [source: `sources/visualization.md` + `sources/ops-ux.md`] (confidence: high para os docs; medium para o fit local)
- Nenhum desses precedentes resolve as quatro filas da fábrica como produto pronto: a tela seria integração nova, não cópia. `[INF]`

## Market & Context

- Alternativa atual: relatório matinal + Forgejo + CLI. Custo de não fazer: troca de contexto, leitura manual de estados fragmentados e risco de aprovar algo incompleto. — [source: `sources/factory-state.md` + ASSUMPTION] (confidence: medium)
- Padrões de mercado convergem: **tabela** para triagem, **Kanban com WIP** para fluxo, **timeline** em outro zoom, **DAG** para investigação de dependência, **cards** para navegação e **matriz** para acúmulo. Troca de visão deve ser pouca, in-page e com estado por view na URL. — [source: `sources/visualization.md`] (confidence: high)
- Para prévia de mídia, hover/tooltip é o formato errado: usar popover/diálogo não modal, dismissível por Escape, persistente, hoverable, com foco de teclado e alternativa de toque. A ideia de "prévia que aumenta no hover" só é boa nessa forma. — [source: `sources/visualization.md`] (confidence: high)
- Filas operacionais devem separar "precisa de você agora", "aguardando aprovação" e "pronto para entregar", ordenando por risco → idade → bloqueio, com checklist verificável, staleness/SLA e auditoria por aprovador. — [source: `sources/ops-ux.md`] (confidence: high)

## Data & Constraints

- `jobs.db` (SQLite WAL): status `queued|claimed|done|failed|needs_human`, tentativas, lease de 1800 s, reaper, journal com hash-chain, `hub_flags.halt`, `queue_fence`. Leitura segura: `mode=ro` + `PRAGMA query_only=1` + busy timeout; nunca reutilizar `job_queue.connect()` (faz DDL/PRAGMA de escrita), nunca checkpointar `-wal/-shm` nem `VACUUM`. Notas/`last_error` podem ter detalhe sensível: não despejar cru. — [source: `sources/factory-state.md`] (confidence: high)
- Ledger `concurrency.jsonl` (campos de posse, PR, head, merge, preserved_reason) e telemetria JSONL; validações em `.specify/validations/<slug>/{validate,evidence,test-roadmap}.md`; releases em `.specify/releases/<slug>/release.md`; mídia em `docs/reports/`. — [source: `sources/factory-state.md`] (confidence: high)
- **Não há fonte única** de "aprovado", "atenção do SWE" ou "pronto para entrega": o estado de PR/CI vem ao vivo do Forgejo e o resto é derivado de validações/releases/mídia/ACR pulverizada. `[NV]` (fonte: sources/factory-state.md)
- Flora: SvelteKit + adapter-node, Svelte 5 runes, Tailwind v4; dados no cliente via `ApiClient` com Bearer, `PermissionStore` por `userId|organizationId`, `WsClient` (`/api/v1/ws?token=`) com backoff; sem load functions/SSR. `[NV]` (fonte: sources/flora-frontend.md)
- Integração Flora↔Autonoma é proibida por contrato; a ponte é só via `autonoma-plugin`, que não tem servidor nem persistência. Qualquer caminho de dados Flora↔fábrica precisa respeitar essa fronteira. `[NV: HQ AGENTS.md citado no brief + este repo]`, mecanismo exato `[NV]`.
- "ESTADO FINAL ACEITÁVEL" é requisito do operador: 100% do trabalho, imagens obrigatórias corretas ou `N/A` explícito, identidade/logo MDMV, PR babysitted até GREEN. É checklist de aprovação, não campo existente na fila. `[NV: requisito declarado pelo operador]`
- Acessibilidade: WCAG 2.2 AA é testada no Flora com axe. `[NV]` (fonte: sources/flora-frontend.md)
- Volume real: 3 jobs `done` na abertura; pico desconhecido `[NV]`. Escala dos formatos não foi testada empiricamente `[NV]`.

## Evidence Against the Idea

- **Derivação sem fonte única**: as quatro filas seriam heurísticas sobre dados fragmentados; um rótulo errado de "pronto para entrega" pode causar aprovação prematura. `[NV]` (fonte: sources/factory-state.md)
- **Exposição de dados internos**: notas, erros, caminhos e PRs da fábrica em um workspace multiusuário do Flora; gating só de UI é insuficiente. `[NV]` (fontes: sources/factory-state.md, sources/ops-ux.md)
- **Caminho de dados inexistente**: o bridge não tem servidor/persistência, e a integração direta Flora↔Autonoma é proibida; construir um proxy/endpoint aumenta acoplamento e manutenção. `[NV]` (fontes: sources/flora-frontend.md, specs/181-versioned-adapter a 183-principal-scopes)
- **Redundância possível**: morning report e health server já entregam parte do valor para 1 usuário; a tela pode não pagar o custo. `[NV]` + `[INF]`
- **Complexidade de tempo real + múltiplos formatos**: SSE/WS, múltiplas views e acessibilidade elevam o custo; a escala real é desconhecida. `[NV]` (visualization)
- **Hover preview de mídia** como tooltip falha em toque, teclado e WCAG 1.4.13; só é defensável como popover/diálogo. `[NV]` (fonte: sources/visualization.md)

## Gaps & Open Questions

- `[NEEDS CLARIFICATION: NC-3]` — tela single-user (SWE) ou multiusuário por organização do Flora? Define auth, tenancy e se dados internos podem ser exibidos.
- **NC-1**: qual caminho de dados? Evidência aponta para endpoint server-side da fábrica (estender `factory_health_server.py` ou API própria do hub) consumido por proxy/backend do Flora; ler SQLite do browser é inviável e o bridge não serve. Endpoint e autoria seguem `[NV]`.
- **NC-2**: regras exatas de derivação das quatro filas e como marcar `[NV]`/stale sem falsa autoridade; fonte fragmentada.
- Volume/escala reais e pico de jobs: `[NV]`.
- Como mapear dados da fábrica para permissões/organizações do Flora: `[NV]`.
- Se a tela deve ser read-only ou permitir ações (aprovar, pedir mudança): fora da proposta original; `[NV]`.

## Sources

- Locais: `sources/flora-frontend.md`, `sources/factory-state.md`, `sources/visualization.md`, `sources/ops-ux.md` (neste diretório); `specs/181-versioned-adapter`, `specs/182-http-transport`, `specs/183-principal-scopes` e `AGENTS.md` deste repo; `flora/apps/frontend`; `mdmv-dark-factory`.
- Web (sanitizadas, públicas, https): as URLs listadas em `sources/visualization.md` e `sources/ops-ux.md` — hosts `nngroup.com`, `atlassian.com`, `support.atlassian.com`, `docs.github.com`, `w3.org`, `developer.mozilla.org`, `web.dev`, `carbondesignsystem.com`, `sre.google`, `docs.pagerduty.com`, `linear.app`, `design.gitlab.com`, `docs.gitlab.com`.
- Política de URL: todas as fontes web são públicas em `https`, sem userinfo nem credenciais; nenhuma recusa dura foi necessária. Acesso em 2026-12-19.
