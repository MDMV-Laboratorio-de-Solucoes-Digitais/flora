# Decision — Python runtime: bundle vs download on-demand

- Slug: `python-runtime-on-demand-download`
- Date: 2026-12-10
- Verdict: needs-clarification
- Revisit stage: research (responder NC-1..NC-3 com produto/extensão/plataforma/rede; depois shape)
- Concept: `.specify/assessments/python-runtime-on-demand-download/concept.md` @ 2026-12-10

## Artifacts reviewed
- `intake.md`: presente
- `research.md`: presente
- `problem.md`: presente
- `concept.md`: presente (recomendação `none` condicional; opções A/B/C)

## Scorecard (6 critérios; sem soma/média/peso)
| Critério | Score | Justificativa (1 linha, ancorada) |
|---|---|---|
| Problem validity | adequate | A incerteza de distribuição existe como pergunta real (intake), mas sem produto nomeado não há evidência de dor medida. |
| Evidence strength | weak | Research traz padrões gerais [S1-S8], porém NC-1..NC-3 bloqueiam evidência do caso concreto; afirmações carregáveis do alvo estão [NV]. |
| Value vs cost of inaction | unknown | Sem tamanho atual, plataformas e perfil de rede do alvo (NC-1..NC-3), valor/custo não é mensurável. |
| Feasibility/appetite fit | adequate | Padrões gerais mostram B viável com pin+hash+cache+UX (S1,S3,S4,S5), mas viabilidade local do alvo é [NV]. |
| Strategic fit | unknown | Não se sabe qual produto/roadmap é afetado; não compensar evidência fraca. |
| Risk posture | weak | Download-on-demand amplia supply-chain/offline/UX (S1,S3,S4,S6) e o alvo pode ser ambiente com allowlist estrita (intake). |

## Trava do `go` (conferida)
- Problem validity ≥ adequate: **sim** (adequate).
- Evidence strength ≥ adequate: **não** (weak).
- Conceito recomendado presente com `Recommended option ≠ none`: **não** (`none`).
=> `go` proibido.

## Kill vs clarify
- Kill estrutural (K1-K5): não evidenciado. Não há prova de problema-fantasma; apenas falta contexto.
- needs-clarification: **C1** (evidência fina para o caso concreto), **C2** (recomendação `none` por falta de produto), **C3** (unknowns NC-1..NC-3).

## Matriz de disposições (camada ASSESS)
| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Baixar Python on-demand na 1ª execução da extensão (conforme enunciado) | DEFER | M | M | B | M | Tecnicamente possível em padrões gerais, mas sem produto/plataforma/offline/origem/integridade não há decisão segura. |

Regra ≥8: n/a (1 item). Zero DEFER/AVOID/REJECT: n/a.

## Mapeamento disposição↔veredito
- Padrão: DEFER => needs-clarification. Aplicado sem divergência.

## Rationale
O research confirma que download-on-demand é um padrão existente (PyApp/PBS+uv), mas só é seguro/operável com artefatos pinados, verificação de integridade, cache transacional, UX de 1ª execução e origens compatíveis com a rede do usuário (S1,S3,S4,S5,S6). A pergunta do operador não identifica o produto/extensão, a distribuição Python, as plataformas nem a restrição offline/allowlist. Com Evidence strength `weak`, `Recommended option: none` e unknowns bloqueantes, o veredito é `needs-clarification`.

## Evidence Against the Idea (resumo)
- Offline/allowlist corporativa pode inviabilizar 1ª execução (S1,S6, intake).
- Supply-chain/licença/disponibilidade exigem pin+hash+assinatura e política clara (S3,S4,S6).
- Complexidade de cache/rollback pode superar ganho de tamanho (S1,S8).

## Handoff (para specify — NÃO EXECUTAR; exige R1: Verdict: go neste decision.md)
- Bloqueado. Não oferecer specify como ação executável porque `Verdict: needs-clarification` (R1 não satisfeita).
- Quando NC-1..NC-3 forem respondidas: revisitar research/shape e só então emitir `Verdict: go` se a trava for satisfeita.

## Auditoria lexical
- Verdict: needs-clarification (uniforme). OK.
- DEFER/AVOID/REJECT contagem: 1 DEFER, 0 AVOID, 0 REJECT. OK.
- Trava: problem adequate; evidence weak (falha); recommendation none (falha) => go proibido. OK.
- Nenhum [NV]/[INF] sustentando strong. Critérios com [NV] não acima de NC. OK.
- Recommended option none => NC (não go). OK.
- Concept declarado. Artifacts reviewed completo. OK.
- Menções a specify com R1 ao lado. OK.
