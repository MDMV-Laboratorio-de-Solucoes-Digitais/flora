# Decision: sinal ResyncRequired no lag do hub WS

- **Slug**: 223-ws-resync-on-lag
- **Decided**: 2026-12-13
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · problem.md ✓ · concept.md ✓ (`.specify/assessments/223-ws-resync-on-lag/concept.md@2026-12-13`)
- **Scale**: rota curta — 1 eixo sequencial (`hub-lag-catchup`) · 5 itens · completa com shape mínimo

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Lacuna silenciosa provada no código (warn-only); frequência baixa (cap 256) limita o teto. |
| Evidence strength | strong | Loop do hub, client e catch-up existentes lidos integralmente `[EV-local]`. |
| Value vs. cost of inaction | adequate | Transforma corrupção silenciosa de UI em resync automático pelo caminho já provado; custo de adiar é lacuna invisível sob carga. |
| Feasibility / appetite fit | strong | 1 variante de enum + 1 branch no loop + 1 case/helper no client; infra de catch-up pronta. |
| Strategic fit | strong | Completa o desenho documentado (Postgres autoridade, hub best-effort, cliente ressincroniza) e deixa multi-nó como ciclo próprio nomeado. |
| Risk posture | adequate | Aditivo e best-effort; risco residual = compatibilidade com cliente antigo (default seguro, testado). |

Lock check: ① problem adequate ✓ · ② evidence strong ✓ · ③ `Recommended option: Option 2 ≠ none` ✓.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Variante `ResyncRequired{skipped}` + envio no Lagged | ADOPT | A | A | A | A | Fecha o elo que faltava entre hub e catch-up REST existente. |
| 2. Cliente: case dispara catch-up (canal ativo + DM listeners) via helper único com o `open` | ADOPT | A | A | A | A | Reusa os dois caminhos provados de (re)connect sem duplicar lógica. |
| 3. Testes unit dos dois lados (serialização + dispatch) | ADOPT | A | A | M | A | Provas baratas nos harnesses existentes (Rust unit + Vitest websocket.test). |
| 4. Replay in-band com retenção de envelopes | AVOID | M | M | B | M | Estado novo para caso raro, duplicando catch-up REST. |
| 5. Hub multi-nó via Valkey pub/sub | DEFER | M | M | M | A | Desenho próprio (subscribe+dedupe+presença); próximo candidato nomeado. |

Counts: DEFER 1 · AVOID 1 · REJECT 0 (5 itens).
Divergência: nenhuma no selecionado (Option 2 = itens 1–3).

## Verdict & Rationale

**go** — specify Option 2. A infraestrutura de recuperação já existe e é exercitada a cada reconnect; falta apenas o aviso no momento exato da perda. Uma variante aditiva e um case fecham o resíduo "replay além do catch-up" sem retenção nova nem mudança de protocolo cliente→servidor.

## If go — Handoff to `/speckit.specify`

- **Problem**: lag do hub perde eventos em silêncio; cliente exibe lacuna até o próximo fetch/reconnect.
- **Chosen approach**: `ResyncRequired{skipped}` ao socket que lagou; cliente roda o catch-up de canal+DM (helper único com o open).
- **In scope**: enum Rust + branch no loop; union+case+helper no client TS; unit tests dos dois lados; leg websocket como regressão.
- **Out of scope**: replay in-band; hub multi-nó/Valkey; presença distribuída; capacidade/cursor.
- **Success metrics**: serialização estável testada; dispatch testado no client; leg websocket 13/13; frontend check/unit verdes.
- **Carried-forward unknowns**: A1 (compat cliente antigo — default seguro testado); A2 (`skipped: u64` direto); NC-2 multi-nó = próximo ciclo nomeado.

## Auditoria lexical (§7)

- `Verdict: go` presente e uniforme ✓ · contagem DEFER/AVOID/REJECT = 1/1/0 ✓
- Trava: problem adequate ✓ · evidence strong ✓ · `Recommended option ≠ none` ✓
- Nenhum `strong` só com `[NV]`/`[INF]` ✓ · `Concept:` declarado ✓ · `Artifacts reviewed:` completo ✓
- Specify só com R1 ao lado ✓
