# Decision: Visibilidade operacional da fábrica no Flora

- **Slug**: `flora-factory-jobs-monitor`
- **Decided**: 2026-12-19
- **Veredito**: `go`
- **Go scope**: `conditional`
- **Artifacts reviewed**: `intake.md` (presente), `research.md` (presente), `problem.md` (presente), `concept.md` (presente, `Recommended option: B`)
- **Concept**: `.specify/assessments/flora-factory-jobs-monitor/concept.md@2026-12-19`

## Scorecard

| Critério | Nota | Âncora (1 linha) |
|---|---|---|
| Problem validity | adequate | Dor real do operador (estado fragmentado) comprovada por workarounds observados, mas demanda de UI não validada por uso. |
| Evidence strength | adequate | Leitura local (frontend, fila, artefatos) + fontes web citadas; demanda e escala multiusuário seguem `[NV]`. |
| Value vs cost of inaction | adequate | Morning report/CLI/health server já entregam parte do valor; a tela só paga se reduzir triagem e erro de aprovação. |
| Feasibility/appetite fit | adequate | Cabe num medium: tela read-only no Flora + endpoint read-only; caminho cross-repo é o custo principal. |
| Strategic fit | adequate | Alinha ao objetivo do operador e à governança da fábrica; não é requisito de mercado provado. |
| Risk posture | adequate | Exposição de dados e derivação errada são mitigáveis por condições verificáveis (authz server-side, fixtures). |

Trava do `go`: Problem validity ≥ adequate ✔ · Evidence strength ≥ adequate ✔ · `Recommended option ≠ none` (B) ✔.

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Tabela densa como visão padrão | ADOPT | A | A | A | A | Cobre triagem/comparação e é o padrão recomendado pela pesquisa. |
| 2. Quadro Kanban com WIP para fluxo | ADOPT | A | A | M | A | Expõe gargalo por coluna; sem WIP vira depósito. |
| 3. Timeline/Gantt no v1 | DEFER | M | A | M | B | Só responde prazo/janela; pesa com muitos itens. |
| 4. DAG de dependências no v1 | DEFER | M | A | M | B | Modo de investigação; vira emaranhado em pipeline denso. |
| 5. Prévia de mídia em hover como tooltip | REJECT | B | B | M | B | Falha em toque/teclado e WCAG 1.4.13. |
| 6. Prévia de mídia em popover/diálogo acessível | ADAPT | A | A | A | M | Forma correta do desejo original; exige Escape, foco e toque. |
| 7. Ler SQLite direto do browser/cliente Flora | REJECT | B | B | B | B | WAL, concorrência, credenciais e vazamento; inviável com segurança. |
| 8. `autonoma-plugin` carregar estado/servidor da fila | REJECT | B | B | B | A | Violaria o contrato stdlib-only, sem persistência/estado. |
| 9. Endpoint read-only no hub + proxy Flora com authz server-side | ADOPT | A | A | A | A | Caminho mínimo que respeita a fronteira e permite least privilege. |
| 10. Ações de aprovação/merge pela tela no v1 | DEFER | M | M | M | M | A proposta pede exibição; escrita aumenta blast radius. |
| 11. Tempo real (SSE/WS) no v1 | DEFER | A | A | M | B | SSE é a escolha se justificar; polling curto basta no início. |
| 12. Multiusuário amplo por organização no v1 | DEFER | M | A | M | M | NC-3 é decisão do operador; começa com acesso restrito. |

Contagem: ADOPT 3 · ADAPT 1 · DEFER 5 · REJECT 3. Divergência com o veredito geral: os DEFER/REJECT são itens fora do shape recomendado; o `go` cobre os ADOPT/ADAPT (núcleo read-only) com condições.

## Conditions

O `go` condicional satisfaz R1 somente se o specify carregar estas condições como requisitos verificáveis:

1. **NC-3 resolvida e enforçada**: acesso restrito ao SWE ou regra explícita por organização/permissão do Flora, com autorização **server-side**; o cliente não recebe dado da fábrica antes da checagem.
2. **Caminho de dados dentro do contrato**: endpoint read-only no hub da fábrica (estender `factory_health_server.py` ou API própria) consumido por proxy/backend do Flora; proibido browser→SQLite, import cruzado Flora↔Autonoma e estado no bridge `autonoma-plugin`.
3. **Derivação determinística das filas**: regras com fixtures de teste; cada item carrega `source`, timestamp e link para PR/run/validação; desconhecido/stale rotulado, nunca verde.
4. **Checklist do "ESTADO FINAL ACEITÁVEL" codificado**: trabalho 100%, imagens obrigatórias corretas ou `N/A` explícito, identidade/logo MDMV, PR babysitted até GREEN; "pronto" bloqueado se faltar.
5. **Formatos mínimos**: tabela padrão + quadro com WIP; estado da visão/filtros na URL; prévia de mídia em popover/diálogo acessível, nunca tooltip-only.
6. **Segurança e acessibilidade**: WCAG 2.2 AA no fluxo; nenhum segredo, nota crua, `last_error` ou dado de outra organização em UI/log; secret scan no caminho.

## Handoff (mínimo)

- **Problema**: estado da fábrica fragmentado e sem lugar único confiável para o operador decidir.
- **Conceito recomendado**: B — tela read-only no Flora com as quatro filas, tabela/quadro, checklist de aprovação e links auditáveis, alimentada por endpoint read-only com authz server-side.
- **Dentro do escopo**: exibição read-only, derivação testada, visões tabela/quadro, prévia acessível, autorização.
- **Fora do escopo**: escrita/aprovação pela tela, DAG/timeline, tempo real avançado, multiusuário amplo sem decisão.
- **Sucesso**: triagem em < 1 min, 100% dos itens auditáveis, 0 aprovação sem checklist, 0 vazamento, WCAG AA.
- **Unknowns carregados**: NC-3 (operador), endpoint/autoria do caminho de dados, regras exatas de derivação, volume real.
