# Decision: relay multi-nó do hub via Valkey com tag de origem

- **Slug**: 224-multi-node-hub
- **Decided**: 2026-12-13
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · problem.md ✓ · concept.md ✓ (`.specify/assessments/224-multi-node-hub/concept.md@2026-12-13`)
- **Scale**: rota curta — 1 eixo sequencial (`fanout-atual`) · 5 itens · completa com shape mínimo

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Quebra silenciosa multi-nó provada por leitura (publish sem subscribe); deployment atual é mono-nó — teto adequate. |
| Evidence strength | strong | Superfície inteira lida (messaging, hub, sites, AppState) `[EV-local]`; nenhum fato externo carregado. |
| Value vs. cost of inaction | adequate | Fecha o último resíduo de robustez do Seed e destrava escala horizontal sem quebrar realtime. |
| Feasibility / appetite fit | adequate | Desenho delimitado sobre primitivas existentes; risco concentrado no subscribe (provável por teste com Valkey real). |
| Strategic fit | strong | Postgres segue autoridade; Valkey é capability opcional já adotada; mono-nó byte-idêntico sem messaging. |
| Risk posture | adequate | Best-effort com rede de resync (223); guarda de origem simétrica contra ecos; degradação atual preservada. |

Lock check: ① problem adequate ✓ · ② evidence strong ✓ · ③ `Recommended option: Option 2 ≠ none` ✓.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Envelope serializável com `origin` de processo | ADOPT | A | A | A | A | Pré-requisito do fio e da guarda anti-eco. |
| 2. Relay out (hub local→Valkey, só origin=self) | ADOPT | A | A | A | A | Zero toque nos call sites; alcança os 8+ sites de uma vez. |
| 3. Relay in (Valkey→hub local, só origin≠self, reconexão simples) | ADOPT | A | M | A | A | Fecha ocircuito; A1 provado com Valkey real no teste ignorado. |
| 4. Presença autoritativa distribuída (contadores no Valkey) | DEFER | M | M | M | M | Presença relayada best-effort basta; contadores per-node documentados. |
| 5. Publish assíncrono direto nos call sites | AVOID | A | M | B | M | Espalha preocupação e muda assinaturas sem ganho sobre o relay. |

Counts: DEFER 1 · AVOID 1 · REJECT 0 (5 itens).
Divergência: nenhuma no selecionado (Option 2 = itens 1–3).

## Verdict & Rationale

**go** — specify Option 2. Metade do caminho já existe (publish + tópico tenant-aware); o relay central com guarda de origem simétrica completa o fan-out multi-nó sem tocar nenhum call site, sem virar autoridade nova (Postgres + catch-up seguem) e sem custo algum quando o messaging está desligado.

## If go — Handoff to `/speckit.specify`

- **Problem**: hub in-process confina eventos à réplica de origem; publish no Valkey sem assinante.
- **Chosen approach**: envelope serializável com origem; duas tarefas relay no AppState (out: só self; in: só outros, com reconexão); tópico `flora:hub:v1`.
- **In scope**: flora-messaging (publish/subscribe raw do hub), realtime.rs (origin+serde+predicados), wiring no AppState, testes (unit + ignorado com Valkey real).
- **Out of scope**: presença autoritativa; ordenação global; publish direto em handlers; remover publish legado de Message.
- **Success metrics**: teste Valkey real A→B verde; predicados anti-eco verdes; mono-nó inalterado (suíte+leg websocket); oráculo 170.
- **Carried-forward unknowns**: A1 provado no teste ignorado local; presença cluster-wide best-effort documentada.

## Auditoria lexical (§7)

- `Verdict: go` presente e uniforme ✓ · contagem DEFER/AVOID/REJECT = 1/1/0 ✓
- Trava: problem adequate ✓ · evidence strong ✓ · `Recommended option ≠ none` ✓
- Nenhum `strong` só com `[NV]`/`[INF]` ✓ · `Concept:` declarado ✓ · `Artifacts reviewed:` completo ✓
- Specify só com R1 ao lado ✓
