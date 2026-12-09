# Decision: Fricção de primeiro uso em produção (tema, org única, recriar membro)

- **Slug**: 188-prod-first-run-friction
- **Decided**: 2026-12-09
- **Verdict**: go
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md | sources/{tema-padrao-sistema,org-unica-autoselecao,membro-removido-recriar-senha,erro-posicao-formulario,prior-art-interna,adversarial-seguranca}.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Sessão real de produção observada (`intake.md` S-1/S-2) e confirmada no código nos três itens (`research.md` C-1…C-10). |
| Evidence strength | strong | 6 eixos com `file:line` verificados pelo orquestrador + specs 121/007/135/098; `[NV]` residual é runtime de prod, não-carregante. |
| Value vs. inaction | adequate | Tema/org únicos afetam todo primeiro login; membro é raro mas caro (conta sem acesso utilizável). |
| Feasibility / appetite fit | strong | Opção A é só-frontend, appetite small, endpoints existentes (`POST /auth/select-organization`, reuso sem senha). |
| Strategic fit | adequate | Alinha ao Seed/first-run e fecha lacunas de 121/007; não fecha dependência de backend. |
| Risk posture | adequate | Invariantes preservadas por construção (membership/`jti` server-side, `409` anti-takeover); reset de senha deferido fora da superfície de auth deste ciclo. |

Trava do `go` (§5): ① Problem validity `strong` ≥ adequate ② Evidence strength `strong` ≥ adequate ③ `Recommended option: A` ≠ none — as três juntas, conferidas item a item.

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1 tema-padrão = sistema sem escolha salva | ADAPT | A | A | M | A | Lacuna deliberada de 121 (modo `system` fora de escopo), agora superseded por evidência de produção |
| 2 auto-seleção com exatamente uma organização | ADAPT | A | A | A | A | Mesmo endpoint valida membership e rotaciona `jti`; auto-seleção é só gatilho, zero backend |
| 3 erro de membro junto ao form + reuso da conta em 1 ação | ADAPT | A | A | A | M | Caminho sem senha já existe (`rbac.rs:653-683`); falta proximidade/foco e atalho honesto |
| 4 reset de senha por admin da organização | DEFER | M | B | M | B | Superfície de auth nova sobre o `409` anti-takeover (135); exige threat model em ciclo próprio |

Contagem: DEFER=1 · AVOID=0 · REJECT=0 (4 itens < 8; regra ≥8 não se aplica). Divergência item 4 (DEFER) × veredito `go`: o `go` cobre os itens 1–3 da Opção A recomendada; o item 4 está fora do conceito e volta como assess próprio — sem esta linha, o mapeamento-padrão daria `needs-clarification`.

## Verdict & Rationale

**`go`** para a Opção A (`concept.md`): pacote só-frontend que (1) abre no tema do sistema operacional quando não há escolha salva — respondendo ao relato: sim, esse é o padrão esperado, e hoje falta por decisão de escopo de 121, não por bug; (2) entra sozinho na única organização via o endpoint existente, com saída visível para trocar/criar — a preocupação de segurança não se materializa porque a autoridade continua server-side (sessão/`jti`/membership), nunca no clique; (3) coloca o erro junto ao botão com foco/associação e oferece o reuso da conta existente em uma ação, dizendo a verdade sobre a senha antiga. Supersessões explícitas: exclusão do modo `system` (121) e premissa de seleção sempre manual (007/008) ficam superseded por este `decision.md`; o `409` anti-takeover (135) e o recovery por env (098) permanecem intactos. Conceito: `.specify/assessments/188-prod-first-run-friction/concept.md@2026-12-09`.

Nota de segurança ao operador (fora do código): a tentativa `409` **não** aplicou a senha da screenshot à conta existente (`[EV]` `rbac.rs:605-615`) — ela não virou credencial daquela conta; mas se foi reutilizada em outro lugar, trate-a como exposta e rotacione lá. Resíduo `[NV]`, não bloqueia o ciclo.

## If needs-clarification

- **Blocking questions**: N/A para o `go` (itens 1–3). O item 4 deferido reabre como assess próprio se a hipótese `[NV]` "reuso com senha antiga basta" falhar em uso real.
- **Revisit stage**: N/A.

## If go — Handoff to `/speckit.specify`

(R1: executar o specify somente com este `decision.md` — `Verdict: go` — como gatilho.)

- **Problem**: primeiro uso ignora contexto já conhecido (tema do SO, org única) e o recriar-membro vira beco com erro fora da ação (`problem.md`).
- **Chosen approach**: Opção A — tema `system` como padrão sem escolha salva (salva sempre vence), auto-seleção com exatamente uma org pelo endpoint existente, erro de membro junto ao form com foco/`describedby` e ação de reuso em 1 clique.
- **In scope / out of scope**: **In** — só `apps/frontend` (bootstrap de tema, resolução/guarda de seleção de org, `MemberManager` + i18n pt-BR), testes unitários/E2E de erro e tema, axe AA. **Out** — reset de senha por admin, deleção de contas, `must_change_password`, qualquer backend/migration/piso, preferência de tema no servidor.
- **Success metrics**: os quatro sinais de `problem.md` (SO escuro→escuro sem flash; 1 org→`/tasks` sem clique, 0/≥2 intactos; erro visível sem rolagem com foco; suítes 121/007/135 + axe verdes).
- **Carried-forward open questions**: `[NV]` FOUC/validação em navegador real (specify/E2E); `[NV]` senha da screenshot reutilizada fora do Flora? (higiene do operador); `[NV]` reuso com senha antiga é utilizável pela pessoa real? — se não, abrir assess do item 4 com threat model.
