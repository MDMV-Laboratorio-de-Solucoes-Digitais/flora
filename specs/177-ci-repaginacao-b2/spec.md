# Feature Specification: CI B2 — política de caminhos versionada e rede noturna (CI-177a)

**Feature Branch**: `feature/177-ci-repaginacao-b2`

**Created**: 2026-12-08

**Status**: Draft

**Input**: assess `177-ci-repaginacao-b2` (`intake.md`, `research.md`, `problem.md`, `concept.md`, `decision.md` — `Veredito: go`) + INBOX obrigatório `.specify/memory/INBOX-repaginacao-ci-cd-2026-12-08.md` + bloco 2026-12-08 de `.specify/memory/STATE.md` (Bloco 5, candidato `CI-177a`, 960/3125).

> Estado: os quatro arquivos de código/config desta especificação **já foram alterados na worktree**; este documento descreve o comportamento observável dessa implementação e não pede reimplementação. Evidência [EV] = observada em 2026-12-08 nesta worktree; [NV] = não validada ao vivo/CI/canário.

## Consumidor e contexto

- **Consumidor nomeado**: autores de PR e mantenedores de CI do Flora [EV: `STATE.md`, Bloco 5].
- **Comportamento observável prometido ao consumidor**: PR tocando arquivo `shared` executa os jobs advisory em vez de pulá-los; arquivo sem domínio declarado também executa; execução noturna completa passa a existir; PR docs-only continua pulando os jobs pesados advisory [EV: decisão e diff, com canários [NV]].
- **Governança**: a constituição ratificada, o `AGENTS.md` e o gate script locais prevalecem sobre detalhes de execução do assess hub; os quatro required checks não são alterados [EV: INBOX; `decision.md`].

## User Scenarios & Testing

### User Story 1 — Mudança de configuração não perde sinal advisory (Priority: P1)

Como autor de PR, quero que uma mudança em lockfile, config de CI/gate/policy, toolchain ou workflow execute os jobs advisory, para não descobrir só após o merge que o sinal foi pulado.

**Why this priority**: fecha `CI-01a`, o critério de fechamento do Bloco 5, sem tocar os required [EV].

**Independent Test**: rodar o gate determinístico e inspecionar os filtros `shared`/`unknown` e os `if:` dos dois jobs advisory [EV]; prova canária com PR tocando `scripts/ci/**` [NV].

**Acceptance Scenarios**:

1. **Given** um PR que toca `Cargo.toml`, `Cargo.lock`, `deny.toml`, `supply-chain/**`, `.github/workflows/**`, `scripts/ci/**`, `.specify/memory/constitution.md`, `docs/governance/**`, `Dockerfile` ou `docker-compose.yml`, **When** `changes` recomputa no CI, **Then** `shared == 'true'` e `e2e-browser`/`supply-chain-vet` executam.
2. **Given** um PR que toca apenas `docs/**`, `specs/**`, `.specify/**` ou `**/*.md`, **When** `changes` recomputa, **Then** `docs == 'true'` e os jobs advisory são pulados; os required seguem rodando.
3. **Given** um arquivo fora de todos os domínios declarados, **When** `changes` recomputa, **Then** `unknown == 'true'` e os jobs advisory executam (fail-open para full).

### User Story 2 — Rede permanente de execução completa (Priority: P2)

Como mantenedor de CI, quero uma execução completa agendada, para que falhas fora do diff sejam capturadas mesmo quando a seleção por caminho for fraca.

**Why this priority**: item (5) da instrução obrigatória; é a rede permanente que mitiga o risco do filtro [EV: INBOX].

**Independent Test**: verificar a presença de `schedule` nos dois workflows e o `if:` dos jobs advisory incluindo `github.event_name == 'schedule'` [EV]; observar um run noturno real [NV].

**Acceptance Scenarios**:

1. **Given** o gatilho `schedule`, **When** os workflows disparam, **Then** `e2e-browser` e `supply-chain-vet` executam mesmo com os outputs do `changes` falsos, e os quatro required seguem presentes.
2. **Given** o cron `'17 3 * * *'` em `rust.yml` e `ci.yml`, **When** a agenda dispara, **Then** há execução completa nos dois workflows; sobreposição/custo ainda não medido [NV].

### User Story 3 — Política versionada e deriva detectada localmente (Priority: P3)

Como mantenedor, quero um único conjunto `shared` versionado e um gate que falhe quando ele divergir do workflow, para que a seleção não mude silenciosamente.

**Why this priority**: substitui conhecimento implícito por política auditável, com defensiva em profundidade sobre o oráculo de gate [EV: `research.md`].

**Independent Test**: executar `python3 scripts/ci/check_ci_path_policy.py` no estado atual [EV: PASS, 7 checks] e, em cópia temporária, introduzir divergência para observar exit 1 [NV].

**Acceptance Scenarios**:

1. **Given** `ci-path-policy.json` com `"version": 1` e `shared` idêntico ao filtro `shared` de `rust.yml`, **When** o gate roda, **Then** exit 0 e `ci-path-policy: PASS (7 checks)`.
2. **Given** divergência entre política e workflow, job advisory sem `shared`/`unknown`, required com `if:` ou `continue-on-error: true`, `paths:` no trigger ou `schedule` ausente, **When** o gate roda, **Then** exit 1 com finding correspondente.

### Edge Cases

- `dorny/paths-filter` falha: os jobs advisory não recebem sinal de domínio; a política de `unknown` e o nightly são a mitigação; comportamento remoto [NV].
- `merge_group` e `push` em `dev`/`main`: o job `changes` continua sendo computado; `dependency-review` mantém seu `if:` PR-only documentado [EV: gate local].
- Arquivo sem domínio declarado (por exemplo, novo diretório de código): cai em `unknown` e executa full [EV: filtro no workflow]; canário [NV].
- PR vermelho plantado: a prova de que o agregador falha depende do agregador `if: always()` como required, que é Tier 4 e está DEFER — não é aceitação desta fatia [NV/DEFER].
- Cron idêntico nos dois workflows pode sobrepor execuções noturnas; impacto [NV].

## Requirements

### Functional Requirements

- **FR-001**: O job `changes` DEVE publicar os outputs `ui`, `deps`, `shared` e `unknown` em `pull_request`, `push` e `merge_group`, mantendo `ui`/`deps` da Fase B1 [EV: `rust.yml`].
- **FR-002**: `scripts/ci/ci-path-policy.json` DEVE declarar `"version": 1`, o conjunto `shared` com exatamente `Cargo.toml`, `Cargo.lock`, `deny.toml`, `supply-chain/**`, `.github/workflows/**`, `scripts/ci/**`, `.specify/memory/constitution.md`, `docs/governance/**`, `Dockerfile`, `docker-compose.yml`, e o conjunto `docs`; o filtro `shared` de `rust.yml` DEVE ser idêntico ao da política [EV: arquivos + gate].
- **FR-003**: O filtro `unknown` DEVE começar com `**` e negar todos os domínios declarados (`ui`, `deps`, `shared`, `docs`, `dev-seed.sql`, `scripts/dev-smoke-session.sql`), de modo que arquivo sem domínio resulte em execução completa [EV: `rust.yml`, 23 padrões].
- **FR-004**: Os jobs advisory `e2e-browser` e `supply-chain-vet` DEVEM executar quando `github.event_name == 'schedule'` OU o domínio original (`ui`/`deps`) OU `shared` OU `unknown` for verdadeiro [EV: `if:` nos dois jobs].
- **FR-005**: Um PR cujo diff contenha apenas arquivos de `docs` NÃO DEVE disparar os jobs advisory, e DEVE manter os quatro required [EV: filtros e `if:`; canário [NV]].
- **FR-006**: Os checks required `frontend-build`, `rust-build`, `db-tests` e `dependency-review` NÃO DEVEM ganhar `if:` (exceto o `if: github.event_name == 'pull_request'` documentado de `dependency-review`) nem `continue-on-error: true`; nenhum workflow que gera required check DEVE usar `paths:` no trigger [EV: gate local].
- **FR-007**: `rust.yml` e `ci.yml` DEVEM declarar `schedule` com cron `'17 3 * * *'`, produzindo execução completa; em `schedule`, os jobs advisory DEVEM rodar e os required DEVEM permanecer [EV: arquivos; run real [NV]].
- **FR-008**: `scripts/ci/check_ci_path_policy.py` DEVE falhar fechado (exit 1) nas sete condições de deriva listadas em T-008 e DEVE retornar exit 0 com `ci-path-policy: PASS (7 checks)` no estado consistente [EV: execução local].
- **FR-009**: A política DEVE ser auditável localmente sem dependências externas (stdlib Python) e NÃO DEVE substituir o oráculo autoritativo `check_gate_integrity.py` nem o CI remoto [EV: leitura do script; `check_gate_integrity.py` nesta fatia [NV]].
- **FR-010**: Nenhuma superfície Tier 4 (contexto required, branch protection, required checks, secrets, deploy, promoção `dev→main`, cache entre confianças) DEVE ser alterada; os adiamentos DEVEM constar com motivo e gatilho em `.specify/assessments/177-ci-repaginacao-b2/decision.md` [EV: `git diff` + tabela DEFER].

### Key Entities

- **Política de caminhos**: arquivo versionado (`version: 1`) que declara conjuntos `shared` e `docs` e a regra `unknown_policy`; espelhado no workflow e verificado por gate local.
- **Output de `changes`**: sinal determinístico por domínio (`ui`, `deps`, `shared`, `unknown`), recomputado no CI por execução; usado pelos `if:` dos jobs advisory.
- **Job advisory**: `e2e-browser` e `supply-chain-vet` — sinais não required, com `continue-on-error: true`; skip não bloqueia merge.
- **Check required**: `frontend-build`, `rust-build`, `db-tests`, `dependency-review` — não condicionados por domínio.
- **Rede noturna**: gatilho `schedule` com cron `'17 3 * * *'` nos dois workflows.

### Test Mapping (T-001…T-010)

- **T-001** (FR-001): inspecionar `outputs` do job `changes` em `rust.yml` → `ui`/`deps`/`shared`/`unknown` presentes — [EV].
- **T-002** (FR-002): `python3 scripts/ci/check_ci_path_policy.py` → linha `shared set mirrored in rust.yml (10 paths)` — [EV].
- **T-003** (FR-003): o mesmo gate → `unknown fallback present (23 patterns)`; canário com arquivo sem domínio → [NV].
- **T-004** (FR-004): o mesmo gate → `advisory jobs consider shared and unknown`; inspecionar os `if:` completos com `schedule`/`shared`/`unknown` — [EV]; canário `shared` → [NV].
- **T-005** (FR-005): canário PR docs-only → advisory pulados e required verdes — [NV].
- **T-006** (FR-006): o mesmo gate → `required checks unchanged` e `no workflow-level paths: filter`; `python3 scripts/ci/check_gate_integrity.py` no head do PR — [NV].
- **T-007** (FR-007): o mesmo gate → `nightly full run present in both workflows`; observar run agendado real — [NV].
- **T-008** (FR-008): gate no estado atual → `ci-path-policy: PASS (7 checks)`, exit 0 — [EV]; mutação em cópia temporária (deriva `shared`, remoção de `unknown`, required com `if:`, `paths:`, remoção de `schedule`) → exit 1 — [NV].
- **T-009** (FR-009): verificar ausência de imports de terceiros no script — [EV]; `check_gate_integrity.py` e `check_deploy_workflows.py` no head exato — [NV; self-test do deploy já executado: PASS [EV]].
- **T-010** (FR-010): `git diff` dos workflows e arquivos novos → nenhuma superfície Tier 4 alterada; tabela DEFER presente — [EV]. Fora desta fatia: canário vermelho plantado com agregador — [NV/DEFER].

## Success Criteria

- **SC-001**: `CI-01a` registrada como `fechada` ao final do ciclo, com `shared` versionado + `unknown ⇒ full` + nightly e sem tocar required/protection/secrets/deploy/cache [EV: DoD no `STATE.md`; implementação no worktree].
- **SC-002**: gates locais determinísticos PASS no head exato: `check_ci_path_policy.py` [EV: 7 checks], `check_deploy_workflows.py --self-test` [EV], `check_gate_integrity.py` [NV], parse YAML completo [NV].
- **SC-003**: PR mesclado em `dev` com `frontend-build`/`rust-build`/`db-tests`/`dependency-review` `completed/success` no head exato — [NV]; ACR e roteiro de validação ainda pendentes [NV].
- **SC-004**: canários docs-only, shared e vermelho plantado executados e registrados — [NV]; o terceiro depende de agregador Tier 4 (DEFER).
- **SC-005**: p50 de duração e runner-min/PR medidos após o merge e comparados à baseline 8,75 min e 18,57 runner-min/PR [EV: baseline; resultado [NV]].

## Out of Scope (Tier 4 e demais itens)

- Alterar nome de contexto required, branch protection ou required checks.
- Secrets e credenciais.
- Deploy, prova de gate do mesmo SHA/árvore para deploy e promoção `dev→main`.
- Cache compartilhado entre pools de confiança, regras de save/release e cache-breakers.
- Agregador único `if: always()` como required preservando o nome do contexto protegido.
- Seleção fina por teste como gate sem replay shadow com escape≈0 incluindo fault-injection.
- Reimplementar os quatro arquivos já alterados na worktree; este artifact é documentação de comportamento.

Todos os itens acima estão com **DEFER documentado (motivo + gatilho)** em `.specify/assessments/177-ci-repaginacao-b2/decision.md` — nunca silencioso [EV: INBOX].

## Assumptions

- O consumidor nomeado no Bloco 5 (autores de PR e mantenedores de CI) é o público desta mudança [EV].
- A operação é GitHub Actions com `dorny/paths-filter@v4` já em uso na Fase B1 [EV: `rust.yml`; comportamento das negações [NV]].
- Os jobs advisory permanecem advisory (`continue-on-error: true`), então pular/executar não altera os required [EV].
- O gate local é determinístico e complementar, não substituto do CI remoto nem do oráculo de gate [EV: docstring do script].
- O cron `'17 3 * * *'` foi lido dos dois workflows; sobreposição/custo [NV].
