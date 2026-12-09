# Decision: Restaurar canal excluído pela interface

- **Slug**: 189-channel-restore-ui
- **Decided**: 2026-12-09
- **Verdict**: go
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Follow-up nomeado do 187 [EV]: restore existe via API sem descoberta na UI (`research.md`). |
| Evidence strength | strong | Backend/guards/permissões lidos no código @`1adc52f88` com file:line; contrato 187 prova o round-trip. |
| Value vs. inaction | adequate | Recuperação visível fecha o valor do soft-delete; sem ela, delete acidental = perda percebida. |
| Feasibility / appetite fit | strong | Opção A reusa guard + endpoint existentes; backend é só leitura gated nova. |
| Strategic fit | adequate | Fecha follow-up nomeado do 187; purga segue deferida por decisão própria. |
| Risk posture | adequate | Exposição de excluídos mitigada pelo mesmo gate do restore (403); lockstep de piso no mesmo PR. |

Trava do `go`: ① Problem validity `strong` ≥ adequate ② Evidence strength `strong` ≥ adequate ③ `Recommended option: A` ≠ none.

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1 descobrir excluídos + restaurar pela UI | ADAPT | A | A | A | A | Restore+contrato do 187 prontos; falta só leitura gated e a seção na sidebar |
| 2 purga física de soft-deleted | DEFER | M | M | B | B | Exige política de retenção/decisão operacional própria, fora deste appetite |

Contagem: DEFER=1 · AVOID=0 · REJECT=0 (2 itens < 8; regra ≥8 não se aplica). Divergência item 2 (DEFER) × veredito `go`: o `go` cobre a Opção A (item 1); purga volta como ciclo próprio se a política for decidida.

## Verdict & Rationale

**`go`** para a Opção A: ramo `deleted` gated na listagem de canais do workspace (mesma permissão do restore), `deleted_at` no DTO, seção "Canais excluídos" na sidebar para quem pode restaurar, um clique volta o canal com mensagens. Conceito: `.specify/assessments/189-channel-restore-ui/concept.md@2026-12-09`.

## If needs-clarification

- **Blocking questions**: N/A para o `go` (NC-1..NC-3 respondidas no research/shape).
- **Revisit stage**: N/A.

## If go — Handoff to `/speckit.specify`

(R1: executar o specify somente com este `decision.md` — `Verdict: go` — como gatilho.)

- **Problem**: soft-delete sem caminho visível de volta na interface (`problem.md`).
- **Chosen approach**: Opção A — listagem gated de excluídos por workspace + seção na sidebar de canais com Restaurar em 1 clique.
- **In scope / out of scope**: **In** — repo/handler de listagem de excluídos gated + `deleted_at` no DTO, contrato DB novo em lockstep (piso messaging), seção na página de canais + i18n/E2E/axe. **Out** — purga/retenção, restore em massa, mudanças no POST restore/DELETE.
- **Success metrics**: os sinais de `problem.md` (fluxo UI completo em E2E; contrato gated 403/200 + isolamento; suíte 187 e axe verdes).
- **Carried-forward open questions**: `[NV]` comportamento visual com muitos excluídos (cap/ordenação) a validar no roadmap.
