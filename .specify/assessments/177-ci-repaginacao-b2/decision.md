# Decision: repaginação de CI/CD — Fase B2 (CI-177a)

- **Slug**: 177-ci-repaginacao-b2
- **Decided**: 2026-12-08
- **Veredito**: go
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md

Veredito: go

> Portaria R1 (`.specify/memory/constitution.md`): o veredito literal `go` autoriza especificação e PRs da Fase A/B, **não** autoriza alterar branch protection, contextos requeridos, secrets, cache-breakers entre pools de confiança, deploy nem promover `dev→main` [EV: INBOX e STATE]. O `go` abaixo é, portanto, **scoped a `CI-177a`**.

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Baseline medida [EV: 8,75 min p50, 18,57 runner-min/PR] e consumidor nomeado (autores de PR e mantenedores de CI) no bloco 2026-12-08 do `STATE.md`; risco concreto de skip de sinal advisory em mudanças de configuração/gate/policy. |
| Evidence strength | adequate | Baseline, decisão do Bloco 5 (960/3125), diff dos workflows e dois gates locais PASS são [EV 2026-12-08]; comportamento remoto, canários e medição pós-merge são [NV], explicitamente registrados em `research.md`. |
| Value vs. inaction | strong | Fecha `CI-01a` com `fechamento=4` segundo a decisão registrada; mantém inação custeada pela baseline [EV]. Ganho numérico pós-mudança ainda não medido [NV]. |
| Feasibility / appetite | strong | Opção C de appetite small já está implementada no worktree nos quatro arquivos listados em `research.md`; gates locais `check_ci_path_policy.py` e `check_deploy_workflows.py --self-test` PASS [EV]. |
| Strategic fit | adequate | Alinha-se à instrução obrigatória e à governança local (gate script como oráculo autoritativo); não mexe em gate/floor/protection. Partes maiores da instrução ficam fora do escopo por Tier 4. |
| Risk posture | adequate | Riscos identificados (deriva policy↔workflow, filtro `unknown`, regex em vez de parser YAML, cron duplicado) e mitigadores registrados; nenhum required ganhou `if:`/`continue-on-error`, e não há `paths:` no trigger [EV: gate local PASS]. Riscos remotos permanecem [NV]. |

## Verdict & Rationale

**Veredito: go**, limitado à fatia `CI-177a`. A decisão do Bloco 5 registrou impacto 4 × confiança 5 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 4 = **960/3125** para o candidato que torna `changes` conservador, com `shared` versionado, fallback `unknown ⇒ full`, jobs advisory condicionais e `schedule` nightly [EV]. A opção recomendada em `concept.md` corresponde ao que já está na worktree; os gates locais determinísticos passaram [EV]. Não é `needs-clarification` porque a implementação e o oráculo local estão observáveis; os unknowns remanescentes são de verificação remota/canário e seguem como carried-forward, não como bloqueio de especificação. Não é `kill` porque o problema é real e mensurado. Rollback: reverter o PR/merge dos quatro arquivos, sem alterar proteção nem gates.

## If needs-clarification

Não aplicável ao veredito `go`. Os pontos em aberto seguem registrados em `research.md`/`problem.md` e são transportados no handoff abaixo.

## If go — Handoff to `__SPECKIT_COMMAND_SPECIFY__`

- **Problem**: autores de PR e mantenedores de CI pagam jobs advisory irrelevantes e podem perder o sinal em mudanças de configuração/gate/policy, sem rede noturna; baseline 8,75 min p50 / 18,57 runner-min/PR [EV].
- **Chosen approach**: Opção C / `CI-177a` — `shared` versionado em `scripts/ci/ci-path-policy.json` espelhado em `rust.yml`, output `unknown` com fallback fail-open, advisory `if:` com `schedule`/`shared`/`unknown`, `schedule` nightly nos dois workflows e gate determinístico de consistência. Já implementado; documentar, não reimplementar.
- **In scope / out of scope**: escopo = outputs do `changes`, filtros `shared`/`docs`/`unknown`, condicionamento dos jobs advisory, agendamento noturno, gate de política e os quatro required intactos. Fora = todos os itens Tier 4 listados abaixo e seleção fina por teste sem replay shadow.
- **Success metrics**: `CI-01a` fechado; `check_ci_path_policy.py` PASS [EV]; `check_gate_integrity.py`, parse YAML completo, canários e medição pós-merge [NV]; required verdes no head exato [NV].
- **Carried-forward open questions**: canários docs-only/shared/vermelho-plantado; validação remota de `schedule` e do filtro `unknown`; medição pós-merge; `check_gate_integrity.py` no head do PR; cron duplicado; replay shadow para seleção fina; estado ao vivo de proteção/aprovações/deploy [NV].

## DEFER documentado (Tier 4 e demais partes fora desta fatia)

Registro exigido pela instrução obrigatória: "Exceção ou adiamento só com DEFER documentado no ciclo (motivo + gatilho), nunca silencioso" [EV: INBOX].

| Item | Motivo do adiamento | Gatilho para retomar |
|------|---------------------|---------------------|
| Agregador único `if: always()` como required, preservando nome do contexto protegido | Exige alterar contexto required/branch protection: Tier 4 | Autorização explícita do SWE/operador |
| Alterar nome de contexto required, required checks ou branch protection | Tier 4; a instrução manda parar e escalar | Autorização explícita do SWE/operador |
| Secrets e credenciais | Tier 4 | Autorização explícita do SWE/operador |
| Deploy / prova de gate do mesmo SHA/árvore / promoção `dev→main` | Tier 4; deploy e promoção são decisão humana | Autorização explícita do SWE/operador |
| Cache persistente por pool de confiança (save só em push, release sem cache, cache-breakers) | Tier 4: cache compartilhado entre confianças | Autorização explícita do SWE/operador |
| Seleção fina por teste como gate | Instrução exige replay shadow com escape≈0 incluindo fault-injection antes de virar gate | Replay shadow aprovado com escape≈0 e fault-injection |
| Canários (docs-only, shared, vermelho plantado) | Não executados nesta fatia [NV]; o terceiro depende do agregador Tier 4 | Execução e registro de evidência no validate |
| Full run pós-merge | Não observado nesta fatia [NV]; depende de evento de merge após o PR | PR mesclado em `dev` com evidência do run |

Nenhum desses itens foi alterado silenciosamente: os quatro required seguem sem `if:` (exceto o `if:` PR-only documentado de `dependency-review`) e sem `continue-on-error: true`, e nenhum workflow que gera required check usa `paths:` no trigger [EV: `check_ci_path_policy.py`, 7 checks, 2026-12-08].
