# Decision: host-split do build único — landing em flora.mdmv.com.br

- **Slug**: landing-flora-mdmv-com-br
- **Decided**: 2026-12-13
- Verdict: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · problem.md ✓ · concept.md ✓ (`.specify/assessments/landing-flora-mdmv-com-br/concept.md@2026-12-13`)
- **Scale**: rota curta — 1 eixo sequencial (`superficie-publica-atual`) · 6 itens · completa com shape mínimo

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Acoplamento landing/login no mesmo endereço é fato `[EV]`; valor é de posicionamento, não de defeito — adequate honesto. |
| Evidence strength | strong | Landing viva fetchada `[EV]`; rotas e DNS `(não resolve)` verificados; desenho ancorado no código existente. |
| Value vs. cost of inaction | adequate | Endereço público da marca deixa de responder; custo de adiar é só isso — adequate. |
| Feasibility / appetite fit | adequate | Código é pequeno (decisão por host na raiz); DNS/painel são atos do operador fora do build — appetite medium honesto. |
| Strategic fit | strong | Separa público de interno sem nova codebase, sem tocar API/staging/OIDC. |
| Risk posture | adequate | Riscos delimitados (loop de redirect, cache entre hosts) com prova por teste; rollback = remover o domínio. |

Lock check: ① problem adequate ✓ · ② evidence strong ✓ · ③ `Recommended option: Option 2 ≠ none` ✓.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Host-split no mesmo build (landing no .com.br, raiz qzz→login) | ADOPT | A | A | A | A | Menor mudança que entrega os dois endereços pedidos. |
| 2. DNS + TLS do flora.mdmv.com.br (ato do operador) | ADOPT | A | M | A | A | Sem DNS nada resolve; é pré-condição externa nomeada (NC-1 `[NV]`). |
| 3. CTA da landing para login absoluto qzz.io | ADOPT | A | A | M | A | Fecha o funil público→interno sem depender de host relativo. |
| 4. App estático separado só-landing | AVOID | M | M | B | M | Duplica build/manutenção do mesmo conteúdo. |
| 5. Alias/redirect .com.br → qzz.io (landing continua lá) | AVOID | A | A | B | B | Não move a landing — contraria o pedido. |
| 6. Manter landing na raiz e login em subpath | DEFER | A | A | B | B | Estado atual; só reconsiderar se host-split falhar no painel (A1). |

Counts: DEFER 1 · AVOID 2 · REJECT 0 (6 itens).
Divergência: nenhuma no selecionado (Option 2 = itens 1–3); item 2 é pré-condição externa, não código.

## Verdict & Rationale

**go** — specify Option 2. A landing já é uma rota isolada do mesmo build e o login já vive em `/login`: separar por host é a menor mudança fiel ao pedido, com DNS/TLS explicitamente fora do código (ato do operador) e prova por testes de rota/fetch nos dois hosts.

## If go — Handoff to `/speckit.specify`

- **Problem**: landing pública e login interno dividem o mesmo endereço (qzz.io); o domínio público flora.mdmv.com.br não existe.
- **Chosen approach**: mesmo build, dois domínios; raiz decide pelo host (landing no .com.br; redirect p/ `/login` no qzz.io); CTAs absolutos.
- **In scope**: lógica de host na rota raiz/marketing, links de CTA, testes (unit/e2e existentes cobrindo `/` nos dois hosts se viável), runbook com o segundo domínio.
- **Out of scope**: conteúdo novo da landing; site separado; API/staging; redirects de SEO além da raiz; DNS em si (ato do operador).
- **Success metrics**: com.br serve a landing 200; qzz.io/ redireciona ao login; `/callback` e `(app)` intactos; frontend check/unit/e2e verdes.
- **Carried-forward unknowns**: A1 (segundo domínio no painel), A2 (SSR/hidratação da decisão por host), NC-1 DNS/TLS do operador.

## Auditoria lexical (§7)

- `Verdict: go` presente e uniforme ✓ · contagem DEFER/AVOID/REJECT = 1/2/0 ✓
- Trava: problem adequate ✓ · evidence strong ✓ · `Recommended option ≠ none` ✓
- Nenhum `strong` só com `[NV]`/`[INF]` ✓ · `Concept:` declarado ✓ · `Artifacts reviewed:` completo ✓
- Specify só com R1 ao lado (gatilho do operador + este `Verdict: go`) ✓
