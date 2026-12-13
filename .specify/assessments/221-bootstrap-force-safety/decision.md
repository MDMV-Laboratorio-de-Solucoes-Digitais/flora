# Decision: bootstrap FORCE-safe via secdef

- **Slug**: 221-bootstrap-force-safety
- **Decided**: 2026-12-13
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · problem.md ✓ · concept.md ✓ (`.specify/assessments/221-bootstrap-force-safety/concept.md@2026-12-13`)
- **Scale**: rota curta — 1 eixo sequencial (`superficie-pre-tenancy`) · 5 itens · completa com shape mínimo

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | Quebra pós-flip provada por leitura de policies+call sites `[EV-local]`; circularidade user↔membership torna a rota impossível sob FORCE sem secdef. |
| Evidence strength | strong | Três caminhos lidos integralmente + policies da migration + precedente 213/214 executado `[EV]`. |
| Value vs. cost of inaction | strong | Sem conserto, o flip quebra instalação e recovery silenciosamente — custo no pior momento. |
| Feasibility / appetite fit | adequate | Padrão secdef já provado (213/214); escopo é migration + 2 call sites + probe/grants — appetite medium honesto. |
| Strategic fit | strong | Fecha a última superfície pré-tenant pool-direct conhecida; pré-requisito direto do flip do backlog. |
| Risk posture | adequate | Fail-closed: probe recusa boot com grants errados; ensaio sob `flora_app` antes do merge; rollback = reverter migration+chamadas. |

Lock check: ① problem strong ✓ · ② evidence strong ✓ · ③ `Recommended option: Option 2 ≠ none` ✓.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. `flora_bootstrap_first_tenant` secdef (lock+guard+6 inserts atômicos) | ADOPT | A | A | A | A | Única forma de manter atomicidade sob FORCE (circularidade user↔membership). |
| 2. `flora_count_non_system_organizations` para o status | ADOPT | A | A | A | A | Contagem pool é silenciosamente 0 pós-flip; sinal da tela de login. |
| 3. `flora_replace_password_hash_unconditional` para o recovery de startup | ADOPT | A | A | A | A | UPDATE pool é no-op silencioso pós-flip; CAS existente não serve (hash atual desconhecido no lookup sem-segredo). |
| 4. TenantTx multi-fase com troca de GUC no tx | AVOID | B | B | M | M | Inviável: WITH CHECK de users nega o insert antes do membership existir. |
| 5. Adiar para o runbook (bootstrapar antes do flip) | AVOID | M | A | B | B | Deixa instalação pós-flip e recovery quebrados por desenho. |

Counts: DEFER 0 · AVOID 2 · REJECT 0 (5 itens; regra ≥8 não se aplica).
Divergência disposição↔veredito: nenhuma no item selecionado (Option 2 = itens 1–3); AVOID nomeia as alternativas rejeitadas com prova.

## Verdict & Rationale

**go** — specify Option 2. As policies FORCE provam que nenhum arranjo de GUC resolve a rota (circularidade), e o padrão secdef das specs 213/214 já é a máquina provada para exatamente este problema — este ciclo a estende às três superfícies pré-tenant restantes, com ensaio sob `flora_app` como prova.

## If go — Handoff to `/speckit.specify`

- **Problem**: bootstrap/status/recovery pool-diretos quebram sob FORCE RLS pós-flip (negação, contagem mentirosa, no-op silencioso).
- **Chosen approach**: 3 funções SECURITY DEFINER (criar instalação atômica, contar organizações não-sistema, substituir hash incondicional); handler/status/startup chamam-nas; probe 11→14; grants nas duas superfícies.
- **In scope**: migration nova, `routes/bootstrap.rs`, `config/bootstrap.rs` (overwrite), lista do probe em `main.rs`, `scripts/db/bootstrap_tenant_roles.sql`, ensaio `flora_app`, leg bootstrap.
- **Out of scope**: wildcard expirado; TenantTx; outros repositórios; executar o flip; contratos HTTP.
- **Success metrics**: ensaio sem GUC sob `flora_app` cria/rejeita/substitui; leg 13/13; oráculo 170; probe 14.
- **Carried-forward unknowns**: A1 (ensaio) e A2 (leg) — provados por execução no ciclo; NC-1 fora (wildcard morto, ADR-0007); NC-2 resolvida (probe sem pisos).

## Auditoria lexical (§7)

- `Verdict: go` presente e uniforme ✓ · contagem DEFER/AVOID/REJECT = 0/2/0 registrada ✓
- Trava conferida: problem strong ✓ · evidence strong ✓ · `Recommended option ≠ none` ✓
- Nenhum `strong` sustentado por `[NV]`/`[INF]` ✓
- `Concept:` declarado ✓ · `Artifacts reviewed:` completo ✓
- Menções a specify apenas com R1 ao lado (gatilho do operador + este `Verdict: go`) ✓
