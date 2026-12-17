# Decision: Criar Organização/Workspace em Settings não dá retorno

> **Nota de estado (2026-12-16, pós-merge; append-only):** este assessment foi executado na spec 228 e entregue pelo PR #987 (mergeado em `dev@d83682a1a`, 2026-12-16T14:36Z). Os itens 1–3 da matriz já estão em `dev` (OrganizationManager envia `{name, slug}` e exibe sucesso/erro traduzido; WorkspaceCreate exibe sucesso/erro; chaves i18n existem). Não há specify pendente; o restante abaixo é registro histórico da decisão.

**Veredito: go** · **Concept: ../settings-create-org-workspace/concept.md@2026-12-16** (opção recomendada B; A como subconjunto obrigatório)

## Artifacts reviewed

- `intake.md` presente · `research.md` presente · `problem.md` presente · `concept.md` presente (referido acima).

## Scorecard

| Critério | Nota | Justificativa (1 linha, ancorada) |
|---|---|---|
| Problem validity | **strong** | Defeito de contrato provado por código (C-1..C-3) com usuária real sem retorno (captura). |
| Evidence strength | **adequate** | Organização: `[EV]` em código + fonte axum da versão do lock; workspace: causa `[NV]` como risco nomeado (C-5), não sustentando sozinha a disposição do feedback. |
| Value vs cost of inaction | **adequate** | Criação de org pela UI 100% rejeitada (`[INF]` sobre C-1..C-4); correção é local a 2 componentes + i18n. |
| Feasibility / appetite fit | **strong** | Fluxo canônico já existe no repo (C-6), helper de erro pronto (C-8), sem dependências novas. |
| Strategic fit | **adequate** | Consistente com a regra do operador de feedback traduzido e com a direção "Seed enxuto". |
| Risk posture | **adequate** | Baixo blast radius (componentes de settings); risco residual = causa do workspace desconhecida, mitigado por feedback explícito + teste. |

Nenhuma nota sustentada só por `[NV]`/`[INF]`; nenhuma `strong` sem `[EV]`.

## Verdict & Rationale

**go** (integral, com escopo estreito na opção B). Trava §5: problem validity `strong` ≥ adequate ✓; evidence strength `adequate` ≥ adequate ✓; `Recommended option ≠ none` (B) ✓.

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Enviar `{name, slug}` no POST de organização | ADAPT | A | A | A | A | Único jeito de a criação funcionar (C-1..C-3); espelha o fluxo canônico (C-6). |
| 2. Exibir erro traduzido nos dois formulários | ADOPT | A | A | A | A | `apiErrorMessage` já existe (C-8); remove o silêncio (C-4). |
| 3. Mensagem de sucesso e refresh do workspace | ADAPT | A | A | M | A | Depende de a lista ser barata de atualizar (assumption 2); se não, cai em A. |
| 4. Unificar com o fluxo do `select-org` | DEFER | M | A | M | M | Refactor maior que o problema; gatilho: nova tela de criação de org reutilizando fluxo. |
| 5. Não fazer nada | REJECT | A | A | B | B | C-10: defeito com consumidor real e custo zero de correção relativa. |

Contagem: DEFER=1, AVOID/REJECT=1 (regra ≥8 não se aplica; divergência padrão coberta pela justificativa do item 4). Divergência disposição↔veredito: item 4 DEFER não muda o veredito geral porque os demais ADAPT/ADOPT carregam a entrega e o DEFER tem gatilho nomeado (justificativa em 1 linha).

## Handoff to specify (mínimo)

- **Problema**: cliques de criação em settings sem retorno; organização sempre rejeitada (422).
- **Conceito recomendado**: B (A obrigatório: slug no payload + erros traduzidos; sucesso/refresh do workspace condicionado à assumption 2).
- **Dentro**: OrganizationManager (payload + erro + sucesso), WorkspaceCreate (erro + sucesso), chaves i18n faltantes, testes de componente.
- **Fora**: unificação com select-org, RBAC, contrato da API, redesign.
- **Sucesso**: todo clique termina em mensagem de sucesso ou erro traduzido; teste cobre os dois caminhos.
- **Unknowns carregados**: NC-1/NC-3 (causa do workspace; sessão/papel) `[NV]`; assumption 2 (custo do refresh) `[NV]`.

## Next

Quer que eu rode o specify? (exige R1: este `decision.md` com `Veredito: go`)
