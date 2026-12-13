# Decision: remover métodos pool-direct mortos de SessionRepository

- **Slug**: 220-pool-direct-sessions
- **Decided**: 2026-12-13
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · problem.md ✓ · concept.md ✓ (`.specify/assessments/220-pool-direct-sessions/concept.md@2026-12-13`)
- **Scale**: rota curta — 1 eixo sequencial (`censo-de-chamadores`) · 5 itens · completa com shape mínimo

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Defeito latente datado (falha silenciosa pós-flip no padrão exato do incidente 214), mas sem consumidor vivo hoje — teto adequate honesto. |
| Evidence strength | strong | Censo completo por grep no workspace com contagens por método `[EV-local]`; precedente 214 `[EV]`. |
| Value vs. cost of inaction | adequate | Fecha o resíduo redescoberto por toda ACR e elimina a categoria inteira de uma vez; custo de adiar é baixo mas recorrente. |
| Feasibility / appetite fit | strong | Remoção mecânica em 4 arquivos, 1 impl só, sem migration/probe/piso; compilador como prova final. |
| Strategic fit | strong | Alinha ao padrão FORCE-safe da 214 e ao filtro de consumidor; prepara o flip sem machinery morta. |
| Risk posture | adequate | Risco concentrado na asserção reescrita (A1, provada na leg DB) e em chamador oculto (A2, provado pelo compilador). |

Lock check: ① problem adequate ✓ · ② evidence strong ✓ · ③ `Recommended option: Option 2 ≠ none` ✓.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Remover os 4 writes pool-direct mortos (trait+impl+service wrappers) | ADOPT | A | A | A | A | Zero chamadores `[EV]`; sob FORCE seriam no-op silencioso ou erro espúrio. |
| 2. Remover variante pool de `revoke_for_user_and_organization` (manter `_in_tx`) | ADOPT | A | A | A | A | Uso vivo já é transacional (rbac.rs:789); a variante pool é a cópia insegura. |
| 3. Remover `find_by_id` + `find_active_by_user_id`; asserção do contrato via query direta | ADOPT | A | A | M | A | Leituras pool-direct mentirosas pós-flip; publisher único migrado sem perder força probatória (A1). |
| 4. Endurecer os mortos via novas funções secdef (+probe) | AVOID | A | M | B | B | Machinery permanente sem consumidor — viola o filtro; desenho volta se houver consumidor. |
| 5. Janitor de expiradas / touch de atividade como features | DEFER | M | M | M | M | Sem consumidor nomeado; redesenhar endurecido quando o job existir. |

Counts: DEFER 1 · AVOID 1 · REJECT 0 (5 itens; regra ≥8 não se aplica).
Divergência disposição↔veredito: nenhuma no item selecionado (Option 2 = itens 1–3 ADOPT); AVOID/DEFER descrevem o caminho rejeitado/adiado.

## Verdict & Rationale

**go** — specify Option 2. O censo satura a decisão: os seis métodos não têm consumidor vivo, o único uso em teste migra para query direta sem perder força, e a remoção elimina a classe inteira do defeito que a spec 214 já provou em produção, sem tocar migrations, probe ou pisos.

## If go — Handoff to `/speckit.specify`

- **Problem**: superfície pública de sessões expõe operações pool-direct FORCE-unsafe sem consumidor — armadilha silenciosa para o flip `flora_app`.
- **Chosen approach**: remover trait+impl+service dos mortos; reescrever a asserção do contrato de rotação com query direta; provar com compilador + leg DB de auth.
- **In scope**: `traits/repository.rs`, `repositories/session_repository.rs`, `services/session_service.rs`, 1 asserção em `flora-tests/src/contract/auth.rs`; gates completos.
- **Out of scope**: secdef novas; janitor/touch; outros repositórios; probe/migrations/pisos; promoção (PR #903 é do SWE).
- **Success metrics**: grep dos 6 nomes = 0 em código; workspace test+clippy verdes; leg auth DB verde; oráculo 170 intacto.
- **Carried-forward unknowns**: A1 (força da asserção reescrita) e A2 (chamador oculto) — ambos provados por execução no ciclo; NC-1/NC-2 respondidas no research.

## Auditoria lexical (§7)

- `Verdict: go` presente e uniforme ✓ · contagem DEFER/AVOID/REJECT = 1/1/0 registrada ✓
- Trava conferida: problem adequate ✓ · evidence strong ✓ · `Recommended option ≠ none` ✓
- Nenhum `strong` sustentado por `[NV]`/`[INF]` (censo `[EV-local]` completo) ✓
- `Concept:` declarado ✓ · `Artifacts reviewed:` completo ✓
- Menções a specify apenas com R1 ao lado (gatilho do operador + este `Verdict: go`) ✓
