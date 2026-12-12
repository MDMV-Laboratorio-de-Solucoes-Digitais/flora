# Progresso — Flora (estado verificado)

> **Atualizado:** 2026-11-18T02:16Z · **Âncora:** `github/dev@94fcf19ca`
> **Conteúdo:** fatos locais verificados por comando. Estado remoto/CI é **[NV]**.

## Âncora e gate

- `dev` local = `github/dev@94fcf19ca` (merge da PR #273, ciclo 055) — **[NV]** quanto ao estado remoto ao vivo. `main` remoto em `82ee437f…` segundo ref de tracking local; estado vivo **[NV]**.
- Gate determinístico autoritativo: `python3 scripts/ci/check_gate_integrity.py` → **PASS**, 4 required checks (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`), **8 pisos / 50 total**. ADR-0003 rege merge deliberado após CI verde.
- Worktrees/stashes/branches de feature: zero no checkout compartilhado no início deste ciclo (conforme releitura de estado); esta é uma worktree de feature. Ledger append-only em `.specify/queue/concurrency.jsonl` (runtime, gitignored, ausente nesta worktree).

## Contagens verificadas (por `find`, 2026-11-18T02:23Z; já inclui os artefatos do ciclo 056)

| Artefato | Contagem |
|---|---:|
| `specs/` | 47 diretórios / 202 arquivos |
| `.specify/assessments/` | 44 diretórios / 175 arquivos |
| `.specify/validations/` | 42 diretórios / 43 arquivos |
| `.specify/releases/` | 42 diretórios / 42 arquivos |
| `.specify/bugs/` | 4 diretórios / 12 arquivos |
| `docs/research/` | 135 arquivos (índice em `docs/research/index.md`) |
| `docs/adr/` | 6 arquivos |

`.specify/feature.json` apontava `specs/051-dead-invite-ui` (ciclo fechado) na última releitura do checkout compartilhado; o arquivo é machine-local/gitignored e **não existe nesta worktree** — **[NV]** para o valor atual. Identidade de ciclo é resolvida por inventário/`--dry-run`, nunca pelo nome do branch.

## O que funciona (evidência local)

- API Axum em `flora-api` com Postgres 18; rotas montadas e autenticação por sessão no Postgres (`jti` verificado), OIDC com JWKS, FTS do Postgres autoritativa.
- Suíte Rust: fmt/clippy/deny/build/test verdes (105 passed / 0 failed / 51 ignored no último run completo).
- Frontend Svelte 5: `bun run check` 0/0, lint ok, 42/42 testes, build ok.
- `db-tests` com 8 legs cobrindo 50 contratos DB, fail-closed por env e com piso de auth 13.

## Dívidas registradas

- ADR-0003 (`:19`) e ADR-0006 (`:10,52`) ainda citam "43" (seis legs) — correção depende de aprovação de maintainer: **[NV]**, escalada.
- Fase: `001–009` sem validate/release; `025` sem assessment; `035–038` sem artefatos SDD; `plan.md` ausente em `025–042`; `analyze.md`/`converge.md` ausentes antes de `047`.
- `index.md` na raiz ausente (fora do escopo de `docs/`).
- Falso positivo local: `cargo test --ignored` sem env reporta passes (CI já fail-closed; correção local exigiria 9 helpers/50 chamadores).

## NV

PRs/CI/proteção/merge/releases ao vivo, execução de runners e intenção futura do dono sobre RBAC/RLS/convites: **[NV]**. Nenhuma afirmação remota é feita sem verificação ao vivo neste documento.

## Contagens verificadas (por `find`, 2026-11-18T03:51Z; âncora `262ac042f`)

Atualização append-only após os ciclos 057–059. A nota de 02:23Z permanece
integralmente como registro histórico.

| Artefato | Contagem |
|---|---:|
| `specs/` | 50 diretórios / 224 arquivos |
| `.specify/assessments/` | 47 diretórios / 192 arquivos |
| `.specify/validations/` | 46 diretórios / 47 arquivos |
| `.specify/releases/` | 46 diretórios / 46 arquivos |
| `.specify/bugs/` | 4 diretórios / 12 arquivos |
| `docs/research/` (sem `index.md`) | 135 arquivos |
| `docs/adr/` | 6 arquivos |

Gate autoritativo: `check_gate_integrity.py` PASS — 4 required checks, 8 pisos / 50
total (derivado de `FLOORS`). PR/CI/proteção/merge ao vivo: **[NV]**. ADR-0003/0006
(texto 43) e N3 (FK composto) permanecem escalados **[NV]**, sem alteração.

## Correção de contagens — 2026-11-18T03:52Z (append-only)

A tabela de 03:51Z foi calculada antes de os artefatos deste ciclo entrarem na
worktree. Contagens reais após a inclusão (e após o merge em `dev`):

| Artefato | Contagem |
|---|---:|
| `specs/` | 51 diretórios / 230 arquivos |
| `.specify/assessments/` | 48 diretórios / 197 arquivos |
| `.specify/validations/` | 46 diretórios / 47 arquivos |
| `.specify/releases/` | 46 diretórios / 46 arquivos |
| `.specify/bugs/` | 4 diretórios / 12 arquivos |
| `docs/research/` (sem `index.md`) | 135 arquivos |
| `docs/adr/` | 6 arquivos |

Os números de 03:51Z permanecem como registro do estado anterior à inclusão
dos artefatos do ciclo 060. Estado remoto/CI: **[NV]**.

## Estado verificado — 2026-11-18T15:53:43Z (ciclo 067; append-only)

Contagens obtidas por `find` nesta worktree (já incluem os artefatos do ciclo 067):

| Artefato | Contagem |
|---|---:|
| `specs/` | 58 diretórios |
| `.specify/assessments/` | 55 diretórios |
| `.specify/validations/` | 53 diretórios |
| `.specify/releases/` | 53 diretórios |
| `.specify/bugs/` | 4 diretórios |
| `docs/research/` | 138 arquivos (2 com prefixo `2026-11-18`) |
| `docs/adr/` | 6 arquivos |

Gate autoritativo do alvo: `check_gate_integrity.py` **PASS** — 4 required checks,
8 pisos / 51 total; `--remote` confirma required contexts em `dev` e `main`.
A cifra "50" em notas anteriores estava desatualizada (o piso `workspace` passou
de 2 para 3 no ciclo 064); o histórico permanece intacto.

Remoto observado ao vivo nesta sessão: PR **#285** merged em `9d5f6656f` com
6 checks verdes; nenhum PR aberto em `github`. Não é mais afirmação **[NV]**
para aquele merge específico. Status de CI futuro, Forgejo e produção: **[NV]**.

Entrega deste ciclo: `docs/research/2026-11-18-067-c6-canary-rls-design.md` —
desenho de canário RLS com rollback, sem habilitação em produção (C6, autorizado).
Nenhum código, workflow, migration, ADR ou constituição alterado.

Dívida registrada (não forjada): `docs/research/index.md` cobre até a entrada 046;
as demais entradas do diretório seguem pendentes de indexação retroativa.

## Estado verificado — 2026-11-19T01:58Z (ciclo 068; append-only)

Contagens obtidas por `find` nesta worktree (comandos e saídas em
`.specify/assessments/068-verified-docs-refresh/research.md`):

| Artefato | Contagem |
|---|---:|
| `specs/` | 58 diretórios / 280 arquivos |
| `.specify/assessments/` | 55 diretórios / 232 arquivos |
| `.specify/validations/` | 54 diretórios |
| `.specify/releases/` | 54 diretórios |
| `.specify/bugs/` | 4 diretórios |
| `docs/research/` | 137 arquivos sem `index.md` (138 com ele) |
| `docs/adr/` | 6 arquivos |

Gate autoritativo do alvo: `python3 scripts/ci/check_gate_integrity.py` → **PASS**
(4 required checks, 8 pisos / 51 total); `--remote` confirma os required contexts
em `dev` e `main` (strict, enforce_admins, sem required reviews). ADR-0003 rege
merge deliberado após CI verde observada ao vivo.

Âncora local `dev@cbad031b5` igual a `github/dev@cbad031b5` (0/0 divergência);
nenhum PR aberto no `github`; quatro execuções recentes em `dev` com
`completed/success` observadas via `gh` às 01:55Z. Status de CI futuro, Forgejo,
produção e aprovações: **[NV]**.

Este ciclo corrigiu apenas documentação de estado e um comentário obsoleto em
`flora-api/src/routes/rbac.rs` (handlers reais desde o ciclo 066). Nenhum
workflow, gate, migration, ADR, constituição ou produção foi alterado. A dívida
de indexação retroativa 047+ em `docs/research/index.md` permanece registrada.

### Correção append-only — 2026-11-19T02:10Z (ciclo 068)

A nota das `01:58Z` registrou o snapshot obtido **antes** da materialização dos
artefatos do ciclo 068. Após a criação deles, `find` na worktree final conta:
`specs/` **59 diretórios / 287 arquivos**, `.specify/assessments/` **56 diretórios /
237 arquivos**, `.specify/validations/` **55 diretórios**, `.specify/releases/`
**55 diretórios**, `docs/research/` **137 arquivos** (sem `index.md`). As cifras
anteriores permanecem como registro histórico do momento da medição; nenhuma
linha foi reescrita.

## Estado verificado — 2026-11-19T04:22:55Z (ciclo 072; append-only)

- **Âncora de início:** `dev@cdf50eaff`; gate do alvo `python3 scripts/ci/check_gate_integrity.py` PASS às `04:14:31Z` — `gate-integrity: PASS`, 4 checks, `all 8 db contract floors intact (51 total)`, exit 0.
- **Contagens por `find` neste checkout:** `specs/` 61 diretórios, assessments 58, validations 57, releases 57, bugs 4, `docs/research/` 137 arquivos sem `index.md` (138 com índice). Intervalo 001–070.
- **Ciclo 069:** índice de research verificado 137 arquivos / 137 links / `missing=[]`; dívida 047+ estava fechada por evidência, não reaberta.
- **Ciclo 070:** 3 contratos DB-gated de RBAC aprovados em R4, release `0.2.3` proposta; o CI ainda não os executa (sem leg `rbac`) — exige aprov maintainer, **[NV]**.
- As notas 01:58Z e 02:10Z acima são histórico; nenhuma linha foi reescrita. **[NV]** para CI futuro, Forgejo, produção e aprovações.

### Correção append-only — 2026-11-19T04:23:44Z (ciclo 072)

O snapshot `04:22:55Z` foi medido antes dos artefatos 072. Estado final:
`specs/` 62, assessments 59, validations 58, releases 58, bugs 4, research
137 sem `index.md` (138 com índice). Notas 01:58Z/02:10Z e a nota 04:22:55Z
permanecem intactas; apenas acréscimos.

## Estado verificado — 2026-11-19T23:12Z (ciclo 083; append-only)

- **Âncora:** base local `dev@33d174095` no snapshot 23:11Z; o cabeçalho histórico `dev@94fcf19ca` (`:3`) permanece intacto. Estado remoto, PRs, CI ao vivo e produção: **[NV]**.
- **Gate determinístico local:** `python3 scripts/ci/check_gate_integrity.py` → **PASS** (4 required checks), evidência de `2026-11-19T23:11Z`. CI futuro: **[NV]**.
- **Contagens por `find` (`2026-11-19T23:11Z`, neste checkout):** `specs/` 72, `.specify/assessments/` 69, `.specify/validations/` 68, `.specify/releases/` 68, `.specify/bugs/` 4, `docs/research/` 138 arquivos `.md` (137 sem `index.md`), `docs/adr/` 6.
- **Escopo:** apenas apêndices datados no EOF de `docs/PROGRESSO.md` e `docs/research/index.md`; nenhum outro arquivo alterado.
- **Histórico:** notas `:3`, `:151`, `:159` e `:159-164` intactas; cifras antigas são do momento da medição.

## Estado verificado — 2026-11-20 (ciclo 085; append-only)

- **Âncora:** branch `feature/085-local-first-seed`, commit local `38184fa50`; gate determinístico `python3 scripts/ci/check_gate_integrity.py` → **PASS** (4 required checks, 8 pisos / 51), medido neste checkout.
- **Contagens por `find` (2026-11-20, neste checkout):** `specs/` **75** diretórios, `.specify/assessments/` **72**, `.specify/validations/` **70**, `.specify/releases/` **70**, `.specify/bugs/` **4**, `docs/research/` **137** arquivos sem `index.md` (**138** com ele).
- **Ciclo 085 concluído com evidência local:** clippy, contratos e vitest validados; E2E real `POST /api/v1/bootstrap` → `201`, segunda chamada → `409`, `GET /api/v1/tasks` com token → `200`. Contrato da rota pública: `specs/085-local-first-seed/contracts/bootstrap.md`; nota de arquitetura: `docs/architecture/2026-11-20-085-sem-html-stale-bootstrap.md`.
- **Exceção FR-012:** o bootstrap não verifica posse do e-mail; aplica-se somente a instalação vazia (zero organizações não-sistema). Registrada em `docs/governance/2026-11-20-085-fr-012-bootstrap-sem-verificacao-email.md`, na spec e no contrato.
- **Histórico:** cifras anteriores (59/61/62/69/72 etc.) e todas as notas 2026-11-18/19 permanecem intactas — são registros do momento da medição; nenhuma linha foi reescrita. Checklist `security.md` segue com 12 itens reviewer-owned pendentes, sem marcação `[x]`.
- **[NV]** CI futuro, Forgejo, produção e aprovações ao vivo: reconsultar antes de qualquer merge.

### Revalidação determinística — 2026-11-20T09:34Z

- Gate autoritativo PASS; `gh pr checks 309` mostra 11 `pass` + 1 `skipping`, sem pendências; `reviewDecision` vazio e zero reviews. Proteção de `dev`: 4 required checks, `enforce_admins=true`, nenhum review obrigatório.
- Contagens recontadas: specs 75, assessments 72, validations **71**, releases **71**, bugs 4, research 137 sem `index.md` (138 com ele). Cifras 70/70 anteriores preservadas como registro do snapshot 03:27Z.
- Não existe documento literal “GDD” no repo; o checklist de qualidade `specs/085-local-first-seed/checklists/security.md` permanece reviewer-owned (12 itens `[ ]`), conforme semaphore de implement. Nenhum marcador foi alterado.
- Scripts SDD da factory em `ee71d8db` com `--root .`: os 4 continuam `FAIL` por dívida legada em 75 specs (baseline da hub, não aplicável ao alvo). Nenhum registro novo do ciclo 085; gate do alvo PASS. **[NV]** produção/Forgejo/aprovação de maintainer.

### Decisão do SE — 2026-11-20 (append-only)

- SE substituiu a regra de merge com aprovador distinto/revisão deliberada por: CI/CD GREEN basta para merge autônomo em `dev/`; se não inspirar confiança, o 80/20 imediato é reforçar o CI/CD até inspirar. Emenda em `docs/adr/0003-autonomous-merge-under-deterministic-gates.md` (Status `Accepted`), prevalecendo sobre cláusulas anteriores de aprovação.
- Âncora: `feature/085-local-first-seed` @ `2a9b7e76b`; PR #309. As notas "sem merge" das `09:34Z` permanecem como histórico, não autoritativas. Nenhum código/gate/workflow tocado.

### Merge autônomo #309 — 2026-11-20T09:49:31Z

- PR #309 mesclado em `dev/` sob a regra CI/CD GREEN; merge commit `f350b2774`. Gate `check_gate_integrity.py` PASS no HEAD mesclado; 4 required checks veridos ao vivo antes do merge; `dev` local alinhado. Sem auto-merge/force-push/deleção de branch. **[NV]** produção/Forgejo/aprovações fora do gate.

### Ciclo 086 — leg RBAC no CI — 2026-11-20T10:30Z

- Reforço de CI exigido pela nova regra: 3 contratos RBAC antes invisíveis no CI passaram a rodar no job `db-tests` (`run_leg rbac contract::rbac::db::db_ 3`).
- `check_gate_integrity.py` agora verifica 9 legs / 54 pisos; gate PASS; leg local 3/3; workspace tests verdes. R4 aprovado; R7 `0.4.0→0.4.1`. **[NV]** CI do PR, merge, produção/Forgejo.

## Estado verificado — 2026-11-20T10:50Z (ciclo 087; append-only)

- **Âncora:** `.specify/feature.json` → `specs/087-bootstrap-ci-leg`; branch `feature/087-bootstrap-ci-leg` @ `367a50e79`. Estado remoto/CI ao vivo: **[NV]**; cabeçalho histórico `:3` e todas as notas anteriores intactas.
- **P0 bootstrap fora do gate:** 4 contratos `#[ignore]` em `flora-tests/src/contract/bootstrap.rs` nunca rodavam no CI. Agora cobertos por `run_leg bootstrap contract::bootstrap::tests::db_ 4` em `rust.yml` e `"bootstrap": 4` em `check_gate_integrity.py` — 2 arquivos / 2 linhas alteradas (`+1`/arquivo, `0−`), `git diff --check` limpo.
- **Filtro corrigido após regex mismatch:** `...::db_bootstrap_` casava 0 testes e era rejeitado pela regex do guarda (`:118`); trocado por `contract::bootstrap::tests::db_` (4 testes, regex existente preservada).
- **Evidência:** gate `all 10 db contract floors intact (58 total)` exit 0; `--list` → 4; leg `--ignored --test-threads=1` → 4 passed/4. R4 aprovado; R7 registrado. Nenhum validation/release tocado.
- **Contagens (snapshot 2026-11-20T10:50Z):** `specs/` 76, `.specify/assessments/` 73, `.specify/validations/` 72, `.specify/releases/` 72, `.specify/bugs/` 4, `docs/research/` 137 sem `index.md` (138 com ele). Apêndice append-only; cifras antigas permanecem como registro histórico do momento da medição.
- **[NV]** CI do PR, merge, produção/Forgejo e aprovações ao vivo: reconsultar antes de qualquer decisão de merge.

## Estado verificado — 2026-11-20T11:06Z (ciclo 088; append-only)

- **Âncora:** `.specify/feature.json` → `specs/088-dynamic-gate-oracle`; branch `feature/088-dynamic-gate-oracle` @ `cbc885383`. Estado remoto/CI/PR ao vivo: **[NV]**; cabeçalho histórico `:1` e todas as notas anteriores intactas.
- **Causa raiz recorrente:** o guarda `scripts/ci/check_gate_integrity.py` era um espelho entre `FLOORS` e as legs `run_leg` do `rust.yml`: duas listas escritas à mão, sem visão da workspace de testes. Os `#[ignore]` esquecidos em 086 (RBAC) e 087 (bootstrap) passaram batido por esse motivo.
- **Oráculo dinâmico:** `LEG_RE` extrai as 10 legs `run_leg <label> <filter> <floor>`; `cargo test -p flora-tests -- --ignored --list` descobre os testes (stdout); contagem por `startswith(filter_)`, exatamente uma leg por label e piso igual à contagem. Divergência (rc != 0, lista vazia, label desconhecido, piso/contagem diferentes, leg duplicada) falha fechado.
- **Evidência local:** gate `all 10 db contract floors intact (58 total)` → exit 0; `python3 -m py_compile` → exit 0; diff 1 arquivo (`scripts/ci/check_gate_integrity.py`, `+59/−5`). R4/R7 em materialização no snapshot 11:06Z; nenhum validation/release existente tocado.
- **Contagens (snapshot 11:06Z):** `specs/` 77, `.specify/assessments/` 74, `.specify/validations/` 73, `.specify/releases/` 73, `.specify/bugs/` 4, `docs/research/` 137 sem `index.md` (138 com ele). `find` no checkout confirma 78/75 (incluindo spec/assessment 088 em curso), 73/73/4 e research 138 = 137 + `index.md`. Apêndice append-only; cifras antigas permanecem como registro do momento da medição.
- **[NV]** CI do PR, merge, produção/Forgejo e aprovações ao vivo: reconsultar antes de qualquer decisão de merge.

## Estado verificado — 2026-11-20 (ciclo 089; append-only)

- **Âncora:** branch `feature/089-forgejo-mirror-sync` @ `15203ee78`; `.specify/feature.json` → `specs/089-forgejo-mirror-sync`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20 intactas. Registro canônico: `docs/governance/2026-11-20-089-decisoes-governanca.md` (novo). Estado remoto/Forgejo/CI ao vivo: **[NV]**.
- **Gate autoritativo (decisão explícita do SE):** os 4 scripts SDD da factory (`check_sdd_completeness.py`, `check_converge_append_only.py`, `check_task_id_uniqueness.py`, `check_work_order_dag.py`) **não** são gate do alvo — falham por dívida legada de baseline da hub (75 specs), não são regressão. Gate é `python3 scripts/ci/check_gate_integrity.py` (oráculo dinâmico 088, 10 legs / 58 pisos). Nenhum script SDD promovido a required check.
- **Branch protection (escopo mínimo):** PAT fine-grained `Administration: read` restrito ao repo `flora`; `GITHUB_TOKEN` não serve (sem escopo Admin); secret sugerido `FLORA_BRANCH_PROTECTION_TOKEN`. Nenhuma credencial copiada/exposta. **[NV]** provisionamento e leitura ao vivo.
- **Advisories:** bump `rustls` `0.23.43→0.23.46` resolve 4 advisories canônicos (`Cargo.lock` em `0.23.43`). Recomendação registrada; **não promover gate ainda**. **[NV]** aplicação do bump.
- **Deploy Flora→Coolify (ligação MDMV-Autonoma):** app `Flora-Staging`, deployment `44djh8p8owth5buhmcvgpilb`, commit `15203ee78`, health `200`, rollback image `b1dafae3…`. Fora do gate de merge (ADR-0003). **[NV]** relatório via mensageria cross-session — reconsultar estado real antes de promoção/rollback.
- **Ciclo 089 — espelho Forgejo:** origem `https://forgejo.mdmv.qzz.io/MDMV/flora-workspace.git`; `origin/dev` = `f12a328c` é ancestral de `dev` (fast-forward); job de espelho **não** é required check (ADR-0003).
- **Escopo:** apenas apêndices datados em `STATE.md`/`PROGRESSO.md` e o novo documento de governança; nenhum validation/release/código/workflow/gate/migration/ADR/constituição alterado; nenhuma linha reescrita. **[NV]** remoto Forgejo, job de espelho e proteção ao vivo.

### Execução verificada do espelho — 2026-11-20T13:02Z

- Workflow `.github/workflows/mirror-to-forgejo.yml` criado e parseado com sucesso; evento `push` em `dev`/`main`/tags `v*`, `permissions: {}`, segredos via `env`, guarda de ancestralidade e push sem force.
- Espelho sincronizado agora: `f12a328c4..15203ee78 dev -> dev` (exit 0, fast-forward). **[NV]** secrets e próximas execuções do job.

### Ciclo 090 — bump rustls 0.23.46 — 2026-11-20T15:05Z

- Atualização cirúrgica de `Cargo.lock` (`rustls 0.23.43→0.23.46`) e da exemption cargo-vet correspondente; manifest inalterado. Fecha 4 advisories canônicos (2 medium, 2 low), sem critical/high.
- Gates locais verdes: gate 10 legs/58, `cargo test --workspace`, `cargo deny check bans licenses sources`, `cargo vet --locked` e `git diff --check`. R4 aprovado; R7 `0.4.4→0.4.5`. **[NV]** CI do PR/merge/produção.

## Estado verificado — 2026-11-20 (ciclo 091; append-only)

- **Âncora:** `.specify/feature.json` → `specs/091-governance-ci-audit`; branch `feature/091-governance-ci-audit` @ `673c687ea`. Cabeçalho `:1`, notas 2026-11-18/19/20 e o registro 089 intactos; apenas acréscimo no EOF.
- **Auditoria viva PASS em dev/main:** `python3 scripts/ci/check_gate_integrity.py --remote` → **PASS** (`dev: live required contexts match`; `main: live required contexts match`). 4 required checks (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`), *strict*, `enforce_admins=true`, sem required reviews; gate local PASS (oráculo dinâmico 088, 10 legs / 58 pisos). Zero required checks novos. Leitura via `gh` com PAT `Administration: read` restrito a `flora`; secret `FLORA_BRANCH_PROTECTION_TOKEN` registrado, sem credenciais expostas. **[NV]** reconsulta futura.
- **Workflow de auditoria não required:** `.github/workflows/branch-protection-audit.yml` — `schedule` (`23 4 * * *`) + `workflow_dispatch`, `permissions: {}`, job `branch-protection-audit` **advisory (não required)** com `GH_TOKEN` = `FLORA_BRANCH_PROTECTION_TOKEN`, executando `check_gate_integrity.py --remote`. YAML válido; fora do conjunto de gates obrigatórios (ADR-0003).
- **Constituição v1.4.0 aprovada SE:** emenda `1.3.0 → 1.4.0` (2026-11-20) com migration plan documentation-only — Svelte 5 canônico, sem SQLite, ADR-0001/0002 para mecanismos diferidos, ADR-0003 para merges; rollback = v1.3.0. Nenhuma alteração de código/config/workflow/gate/migration/secret.
- **Deploy de produção [NV]:** só a app `Flora-Staging` existe no Coolify; faltam app de produção, FQDN e revisão. Nenhum deploy de produção reivindicado; fora do gate de merge (ADR-0003). Reconsultar ao vivo antes de promoção/rollback.
- **Advisories:** `apps/frontend/package-lock.json` → **25 advisories (7 high)**. Recomendação: **não promover** gate de advisories; **triar/limpar** os findings. Nenhum check obrigatório novo; **[NV]** triagem e recontagem.
- **Decisão de relatórios:** conforme `docs/governance/2026-11-20-091-relatorios-sem-scripts-sdd.md`, os scripts SDD da factory **não** constam destes relatórios — menção apenas em documento de decisão/governança. Única autoridade de gate: `check_gate_integrity.py` (10 legs / 58 pisos).
- **Histórico/escopo:** cifras e notas anteriores preservadas; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou produção alterado; nenhuma credencial copiada. **[NV]** CI futuro, proteção ao vivo, deploy, Forgejo e aprovações.

## Estado verificado — 2026-11-20 (ciclo 092; append-only)

- **Âncora:** `.specify/feature.json` → `specs/092-npm-lock-sync`; branch `feature/092-npm-lock-sync` @ `bf00caf5c`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20 intactas; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-20-092-package-lock-sync.md` (novo).
- **Sincronização do lockfile derivado:** `apps/frontend/bun.lock` é canônico para CI; `apps/frontend/package-lock.json` foi regenerado com `npm install --package-lock-only --ignore-scripts` em `apps/frontend`, sem tocar o manifesto. Evidência local: `git diff -- apps/frontend/package-lock.json` → `+116/−0`, com `shadcn-svelte 1.8.1` acrescentado à root `devDependencies` e entradas transitivas incluídas; `git diff -- apps/frontend/package.json` vazio.
- **Advisories:** baseline 091 de 25 alerts do Dependabot (7 high) reenumerada após a regeneração; `npm audit --package-lock-only --json` ao vivo → **21 advisories (5 high, 15 moderate, 1 low, 0 critical)**. Fontes distintas, sem comparação estrita. Decisão 089/091 reafirmada de **não promover** advisories a required check; nenhum gate alterado.
- **Promoção dev→main / produção:** não executadas e fora do gate de merge (ADR-0003). **[NV]** estado ao vivo de PR, CI e Coolify; sem app/FQDN/revisão de produção confirmados (somente `Flora-Staging` em 091). Não promover sem verificação ao vivo.
- **Escopo:** apêndices datados em `STATE.md`/`PROGRESSO.md` e nova nota de governança; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou produção alterado; nenhuma credencial exposta. **[NV]** CI, proteção, deploy, Forgejo e aprovações ao vivo.

## Estado verificado — 2026-11-20 (ciclo 093; append-only)

- **Âncora:** branch `feature/093-sveltekit-security-upgrade` @ `b426e4f81`; `.specify/feature.json` → `specs/093-sveltekit-security-upgrade`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20 intactas; apenas acréscimo no EOF.
- **PR #318 (dev→main, produção) bloqueado:** lido ao vivo via `gh` às 19:56Z — `OPEN`/`BLOCKED`; `dependency-review` `fail` no run `44806804503` (`fail-on-severity: moderate`) por 4 advisories em `@sveltejs/kit@2.70.3`: `GHSA-3r8g-jcqq-3p5j` (high) e `GHSA-mw6w-2fmv-pvw3`, `GHSA-rqp5-r3wg-vg35`, `GHSA-6cf5-gc4q-fm3x` (moderate). Detalhes e demais checks em `docs/governance/2026-11-20-093-sveltekit-upgrade.md`.
- **Upgrade 093:** `kit 3.1.1` / `adapter-node 6.0.5` / `svelte 5.57.1` (pares upstream: `vite ^8.0.12`, `vite-plugin-svelte ^7`, `typescript ^6`; adapter exige `kit ^3`). Manifesto local já reflete essas versões no snapshot deste ciclo; lockfiles em sincronização. **[NV]** resultado do `dependency-review` após o bump.
- **Produção:** app e DNS prontos; deploy condicionado à promoção de `main` (PR #318), fora do gate de merge (ADR-0003). Nenhum deploy/promoção executado; **[NV]** estado ao vivo de Coolify, FQDN e revisão.
- **Advisories:** decisão 089/091/092 mantida — **sem promoção** de checagem de advisories a required check. Gate segue `python3 scripts/ci/check_gate_integrity.py` com os 4 required checks da ADR-0003; `dependency-review` permanece required e a correção é via versões corrigidas, não por flexibilização. Scripts SDD fora de gate e de relatórios (089/091).
- **Escopo:** apêndice datado; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou produção alterado por esta nota; nenhuma credencial exposta. **[NV]** CI, proteção, deploy, Forgejo e aprovações ao vivo.

### Promoção e deploy — 2026-11-20T20:38Z

- PR #318 mesclado; `main=761539b9f`. 4 required checks verdes no head promovido; espelho Forgejo de `main` sincronizado. App produção `9q3wuuwkur2kl27py0si785n`, FQDN `https://flora.mdmv.qzz.io`, DNS ativo. Deploy em curso; health e commit efetivo **[NV]** até confirmação.

## Estado verificado — 2026-11-20 (ciclo 094; append-only)

- **Âncora:** branch `feature/094-visao-so-pme` @ `fd25d8f8b`; `.specify/feature.json` → `specs/094-visao-so-pme`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20 intactas; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-20-094-visao-so-pme-integracoes.md` (novo).
- **Produção observada:** app `9q3wuuwkur2kl27py0si785n`, FQDN `https://flora.mdmv.qzz.io`, `/health` **200**, deploy **finished 21:23:59Z** no commit `cee7b0cda`. A nota de 20:38Z registrou "deploy em curso, health [NV] até confirmação" no momento da medição; permanece como histórico. Fora do gate de merge (ADR-0003).
- **Forgejo:** refs do espelho sincronizados; job `mirror` informativo, não required (ADR-0003).
- **Advisories de runtime:** **0**. Decisão 089/091/092/093 reafirmada: sem promoção a required check. Gate inalterado: `python3 scripts/ci/check_gate_integrity.py` (oráculo dinâmico 088), 4 required checks da ADR-0003.
- **Diretriz SO PME:** nota de governança NÃO-normativa, sem emenda constitucional, gate, workflow, migration ou código. Mapa: Coolify/Forgejo implementados e verificados; Grafana+VictoriaMetrics/Uptime Kuma deferidos; agents Autonoma/dark-factory como ligação documental; marketing/monetization/seller ausentes no alvo **[NV]**.
- **Escopo:** apêndice datado; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial exposta. **[NV]** CI futuro, proteção, deploy, Forgejo e aprovações ao vivo: reconsultar antes de agir.

## Estado verificado — 2026-11-20 (ciclo 095; append-only)

- **Âncora:** branch `feature/095-frontend-deploy` @ `29b34aefe`; `.specify/feature.json` → `specs/095-frontend-deploy`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20 intactas; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-20-095-frontend-deploy.md` (novo).
- **404 na raiz:** `https://flora.mdmv.qzz.io/` → **404** (`/tasks` e `/login` também), enquanto localmente `/` e `/tasks` → **200**. Causa raiz: FQDN servia a API Rust, não o frontend. Evidências: `/health` **200**, `/metrics` **200** (`flora_api_up 1`), `/llms.txt` **200** (`# Flora Workspace (flora-api)`); `Dockerfile:5,9,11` só builda/copia/executa `flora-api`; `.github/workflows/docker-staging.yml:34` `context: .` sem `file:`; `apps/frontend/Dockerfile` não usado no deploy.
- **Manifesto do frontend:** `apps/frontend/build/server/manifest.js:33-34` `pattern: /^\/$/` e `:89-90` `pattern: /^\/tasks\/?$/` — rotas presentes no build; `/(auth)` é grupo interno, não URL. A hipótese de rota ausente foi descartada: o defeito é de publicação/roteamento.
- **Decisão:** imagem `flora-web` a partir de `apps/frontend/Dockerfile`, publicada por workflow manual; `flora.mdmv.qzz.io` para o frontend; API em `flora-api.mdmv.qzz.io`; `FLORA_API_BASE_URL` gera `config.js` no entrypoint; CORS da API (`FLORA_APP__CORS_ORIGINS`) deve incluir a origem do frontend. Deploy fora do gate de merge (ADR-0003); nada disso executado por esta nota.
- **[NV] até deploy final:** imagem, app/DNS da API, CORS em produção e medição pós-deploy. Próximos passos de validação: gate `check_gate_integrity.py` + `git diff --check`; build local do container e `GET /`, `/tasks`, `/config.js`; publicar via workflow manual; apontar FQDN para `flora-web`; validar API e CORS no FQDN novo; medir `/`, `/tasks`, `/health` e fluxo no browser; registrar nova nota append-only. Rollback = reapontar FQDN para a imagem anterior, sem force-push.
- **Escopo:** apêndice datado; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial exposta. **[NV]** CI futuro, proteção, Coolify, Forgejo e aprovações ao vivo: reconsultar antes de agir.

## Estado verificado — 2026-11-21T00:15:48Z (ciclo 095; append-only)

- Frontend em produção: `https://flora.mdmv.qzz.io/` **200**, `/tasks` **200**, `/config.js` **200** apontando para `https://flora-api.mdmv.qzz.io`. Página inicial renderizada com "Welcome to Flora", campos Email/Senha e "Sign In".
- API em origem separada: `https://flora-api.mdmv.qzz.io/health` **200**, `/llms.txt` **200**; preflight CORS de `https://flora.mdmv.qzz.io` **200** com `access-control-allow-origin` correto.
- Deploy Coolify `kwzqvvvkeldq2zmyxa12fu3g` **finished** no commit `eea32bdd12ba48222a81990f0f1efd5212520a3b`; app `Flora Web` `uvykanlrkyp5dzrkktaj5bup` builda do Git (`dev`, `/apps/frontend`, `apps/frontend/Dockerfile`), porta 3000.
- PRs #324, #325 e #326 mesclados em `dev`; head `aa1f01b8a`. Gate do alvo PASS; CI verde nos três PRs; build local validado. **[NV]:** E2E autenticado e healthcheck do Coolify não exercitados.

## Estado verificado — 2026-11-21T00:57:59Z (ciclo 096; append-only)

- **Âncora:** branch `feature/096-auth-login-ptbr` @ `1910d1c7d`; `.specify/feature.json` → `specs/096-auth-login-ptbr`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20 e os registros 094/095 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-096-auth-login-ptbr.md` (novo).
- **Falha de login:** `luis.granja@mdmv.com.br` (criado via bootstrap, FR-012 sem verificação de e-mail — nota 085) não entra em `https://flora.mdmv.qzz.io/`. A tela em inglês ("Welcome to Flora / Enter your credentials… / Sign In") foi medida ao vivo às 00:15:48Z (registro 095) e confirmada no código em `apps/frontend/src/routes/(auth)/+page.svelte:145-159`; `handleLogin()` (`:38`) apenas inicia o fluxo OIDC, e o campo de senha não autentica.
- **Diagnóstico OIDC:** defaults `http://localhost:8080` / `flora@localhost` / segredo vazio em `.env.example:59-61` e `OidcConfig::default()` (`flora-core/src/config/oidc.rs`); allowlist vazia (`Vec::new()`, `.env.example:64` comentado, validação em `flora-api/src/routes/auth.rs:105`); nenhum IdP materializado no alvo e `validate()` sem teste de alcançabilidade; nenhuma rota de senha em `create_auth_router()` (`auth.rs`); FR-022 (`specs/001-flora-seed-v0-1/spec.md:271`) nunca implementado; `argon2`/`bcrypt` removidos no ciclo 041; nenhuma migration define `password_hash` (previsto em `specs/001.../data-model.md:19`).
- **Decisão:** fallback local Argon2id + recuperação de credencial por env `FLORA_*` no startup (sem segredo versionado; env ausente → fallback desligado) + tela de login pt-BR com campo de senha funcional e testes (`login-error.svelte.spec.ts`) atualizados. OIDC authorization-code + PKCE/S256 segue primário, sem relaxamento.
- **Gates esperados:** gate do alvo `python3 scripts/ci/check_gate_integrity.py` **PASS** (registrado no diagnóstico; reexecutar no checkout final) e `git diff --check`; testes Rust (hash/verify Argon2id, env no startup, rota local) e contrato de login; `npm --prefix apps/frontend run check` + vitest com rótulos pt-BR; build Docker com `/`, `/config.js` e `/health` → 200, login local → sessão e `/api/v1/tasks` → 200; medição final em navegador real e nova nota append-only. Rollback = reapontar o app Coolify para imagem/commit anterior e remover a env de credencial, sem force-push.
- **Histórico/escopo:** apêndice datado; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial copiada ou exposta. **[NV] até deploy final:** IdP/alcance/allowlist em produção, persistência do `password_hash`, fallback e tela pt-BR após deploy, E2E autenticado com a credencial real e CI/proteção/Coolify/aprovações ao vivo.

## Estado verificado — 2026-11-21T02:12:45Z (ciclo 097; append-only)

- **Âncora:** branch `feature/097-first-seed-once` @ `696849934`; `.specify/feature.json` → `specs/097-first-seed-once`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20/21 intactas; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-097-first-seed-once.md` (novo).
- **Sintoma:** link "É uma instalação nova? Fazer primeira configuração" incondicional em `apps/frontend/src/routes/(auth)/+page.svelte:238-243` (branch `{:else}` da tela de login); em instalação configurada, o bootstrap repetido retorna **409** ("Este workspace já foi configurado", `:140-143`).
- **Causa raiz:** unicidade do bootstrap garantida apenas em `POST /api/v1/bootstrap` (advisory lock `BOOTSTRAP_LOCK_KEY`, `flora-api/src/routes/bootstrap.rs:28-29`, e contagem de organizações não-sistema; 409 em `:238-244`); nenhum sinal de "instalação vazia" é exposto ao frontend. Spec 097 segue template `Draft` no snapshot.
- **Decisão:** exibir o fluxo de primeira configuração somente quando o backend indicar instalação vazia; manter o guardião 409 como defesa final. Gate do alvo PASS registrado no diagnóstico, reexecutar no checkout final.
- **Gates esperados:** `python3 scripts/ci/check_gate_integrity.py` PASS e `git diff --check` limpo; vitest cobrindo os dois estados do link e bootstrap → sessão → `/tasks`; `npm --prefix apps/frontend run check`; build Docker com `/`, `/config.js` e login → tasks; medição em navegador real e nova nota append-only. Rollback = reapontar app Coolify para imagem/commit anterior, sem force-push.
- **Histórico/escopo:** apêndice datado; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado; nenhuma credencial exposta. **[NV] até deploy final:** estado real da instalação, comportamento do link e E2E autenticado; CI/proteção/Coolify/Forgejo/aprovações ao vivo.

## Estado verificado — 2026-11-21T02:52:54Z (ciclo 098; append-only)

- **Âncora:** branch `feature/098-password-recovery` @ `76f936e24`; `.specify/feature.json` → `specs/098-password-recovery`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20/21 intactas; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-098-password-recovery.md` (novo).
- **401 em produção:** login local de `luis.granja@mdmv.com.br` retorna **401** após o deploy da API 096, embora `POST /api/v1/auth/password/login` exista (`flora-api/src/routes/auth.rs:83`, `:443`) e `FLORA_BOOTSTRAP__ADMIN_EMAIL`/`ADMIN_PASSWORD` estejam presentes e corretos na app Coolify `9q3wuuwkur2kl27py0si785n` (conferidos sem exibir segredos). A ausência de log da recuperação é inconclusiva: filtro de `flora_core` suprimido.
- **Causa determinística:** `apply_startup_password` (`flora-core/src/config/bootstrap.rs`) retornava `Ok(false)` se `password_hash` já existia e usava `set_password_hash_if_absent`; conta pré-existente com hash → recuperação ignorada. `Config::load()` e o chamador `flora-api/src/state/app_state.rs:93` estavam corretos.
- **Decisão:** sobrescrever o hash no startup quando ambas as env de recuperação estiverem configuradas e o e-mail existir (update por `user_id`, sem log de senha/hash); sem env, sem escrita e OIDC primário intacto. Env temporárias devem ser removidas após a confirmação do login. Gate do alvo PASS registrado no diagnóstico; reexecutar no checkout final.
- **Histórico/escopo:** apêndice datado; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial copiada ou exposta. **[NV] até deploy final:** resultado do login após deploy, remoção das env, `/health`/CORS e CI/proteção/Coolify/Forgejo/aprovações ao vivo.

## Estado verificado — 2026-11-21T03:24:38Z (ciclo 099; append-only)

- **Âncora:** branch `feature/099-ptbr-ui` @ `7183a33fc`; `.specify/feature.json` → `specs/099-ptbr-ui`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20/21 intactas; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-099-ptbr-ui.md` (novo).
- **Requisito do usuário:** interface 100% pt-BR; outras línguas apenas termos técnicos (`OIDC`, `OAuth`, `API`, `JWT`, `REST`, `AI`, `SSO`, `slug`). Sem multilinguagem, troca de idioma ou fallback para inglês.
- **Inventário:** ~140 strings visíveis hardcoded em ~15 arquivos de `apps/frontend/src`, sem camada de i18n (nenhuma dependência/catálogo de tradução). `app.html:2` já é `<html lang="pt-BR">`; o defeito é só o texto visível em inglês. Login já pt-BR desde 096; exemplo em `routes/(app)/tasks/+page.svelte`: "Tasks" (`:136`), "Refresh" (`:141`), "Title" (`:179`), "Loading..." (`:198`), "No tasks returned for current assignee/org." (`:200`). Maior densidade: tasks (~52), channels (~40), login (~31), ChatLayout (~31), select-org (~24); cifra canônica ~140/~15.
- **Decisão:** dicionário fixo pt-BR (chave → literal) consumido pelos componentes, sem framework i18n/múltiplos locales; termos técnicos preservados; toda string visível (texto, `placeholder`, `aria-label`, `title`, mensagens de estado, botões) passa a vir do dicionário. Gate do alvo PASS registrado no diagnóstico; reexecutar no checkout final.
- **Gates esperados:** `python3 scripts/ci/check_gate_integrity.py` PASS e `git diff --check` limpo; varredura estática sem literais em inglês fora dos termos técnicos; `npm --prefix apps/frontend run check` + vitest com rótulos/dicionário pt-BR; build Docker e medição de `/`, `/tasks`, `/login` em pt-BR; medição em navegador real e nova nota append-only. Rollback = reapontar app Coolify `Flora Web` para imagem/commit anterior, sem force-push.
- **Histórico/escopo:** apêndice datado; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial copiada ou exposta. **[NV] até deploy final:** aplicação das mudanças, build/publicação de `flora-web`, deploy e medição em navegador real de 100% pt-BR nas rotas/componentes; CI/proteção/Coolify/Forgejo/aprovações ao vivo.

## Estado verificado — 2026-11-21T04:19:25Z (ciclo 100; append-only)

- **Âncora:** branch `feature/100-admin-recovery` @ `9cf6775a7`; `.specify/feature.json` → `specs/100-admin-recovery`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20/21 intactas; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-100-admin-recovery.md` (novo).
- **Evidência (applied=false):** produção com bootstrap `available=false` e env de recuperação presentes/corretas, mas `flora-api/src/state/app_state.rs:99` logou `applied=false`; `apply_startup_password` (`flora-core/src/config/bootstrap.rs:96-133`) emitiu warn de e-mail sem correspondência (`:112-114`) e retornou `Ok(false)` (`:115`) porque `find_by_email` (`:111`) não achou o e-mail configurado. O guard de hash pré-existente da nota 098 foi removido; agora o e-mail do administrador real é desconhecido.
- **Decisão:** wildcard explícito — `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` (exatamente `*`) com a senha configurada seleciona o primeiro usuário ativo (`is_active = true`, `created_at ASC LIMIT 1`, sem role/filtro de sistema) e sobrescreve o hash Argon2id restrito a esse `user_id`, sem segredo em log. Sem opt-in, a busca por e-mail permanece e a ausência de correspondência não grava; OIDC primário intacto. Env temporárias removidas da API após o login confirmado.
- **Gate:** `python3 scripts/ci/check_gate_integrity.py` **PASS** registrado no diagnóstico do alvo; reexecutar no checkout final. Fora do gate de merge (ADR-0003); nenhum required check novo.
- **Histórico/escopo:** apêndice datado; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial copiada ou exposta. **[NV] até deploy final:** aplicação da mudança, deploy da API, login com a credencial de recuperação, remoção das env, `/health`/CORS e CI/proteção/Coolify/Forgejo/aprovações ao vivo.

## Estado verificado — 2026-11-21T05:11:11Z (ciclo 101; append-only)

- **Âncora:** branch `feature/101-password-login-wildcard` @ `5890471be`; `.specify/feature.json` → `specs/101-password-login-wildcard`. Cabeçalho `:1` e todas as notas 2026-11-18/19/20/21 intactas; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-101-password-login-wildcard.md` (novo).
- **Evidência (`applied=true` + 401):** em produção, com `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` e a senha configurada, a recuperação do ciclo 100 executou com sucesso — `flora-api/src/state/app_state.rs` logou **`applied=true`** e o hash Argon2id foi gravado no primeiro usuário ativo. Ainda assim, `POST /api/v1/auth/password/login` devolve **401**: a rota resolve a conta pelo e-mail enviado no corpo e o e-mail real do usuário bootstrap é desconhecido. A falha migrou da escrita do hash (100) para a resolução da identidade no login.
- **Decisão:** permitir `email='*'` (exatamente `*`) no corpo de `POST /api/v1/auth/password/login` somente quando `FLORA_BOOTSTRAP__ADMIN_EMAIL` também for `*` (opt-in temporário já ativo). Nesse modo a rota resolve o primeiro usuário ativo (`created_at ASC, id ASC`, sem filtro de role/sistema) e valida a senha contra o hash dele; sem opt-in, `email='*'` é rejeitado, a busca por e-mail segue inalterada e OIDC continua primário. Sem segredo/hash em log ou resposta; env temporárias removidas da app Coolify após login confirmado.
- **Gate:** `python3 scripts/ci/check_gate_integrity.py` **PASS** registrado no diagnóstico do alvo; reexecutar no checkout final. Fora do gate de merge (ADR-0003); nenhum required check novo.
- **Histórico/escopo:** apêndice datado; nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial copiada ou exposta. **[NV] até deploy final:** aplicação da mudança, deploy da API, login wildcard com a credencial de recuperação, remoção das env, `/health`/CORS e CI/proteção/Coolify/Forgejo/aprovações ao vivo.

## Estado verificado — 2026-11-21T13:25:33Z (fechamento)

- Login local em produção: `POST /api/v1/auth/password/login` com `email="*"` retornou **200** e emitiu `session_token`; `next_step=select_or_create_organization`. Frontend pt-BR ativo: `lang="pt-BR"`, rótulos "Entrar", "E-mail", "Senha".
- Deploy da API `pxx1xjtk6ssikhw08o3j8dsq` **finished**; `/` **200**, `/tasks` **200**, `/config.js` **200**, API `/health` **200**, `/api/v1/bootstrap/status` → `available=false`.
- PRs #329/#331/#332/#335/#336/#338/#339 mesclados; `main=2f53abd58`. Gate final PASS (77 floors), CI verde em todos os PRs finais, e2e browser passou, `AGENTS.md` versionado.
- **[NV] remanescente:** E2E autenticado em navegador com a conta real; variáveis de recuperação temporária ainda ativas no Coolify e devem ser removidas/rotacionadas após confirmação do usuário.

## Estado verificado — 2026-11-21T13:36:02Z (complementar)

- E-mail real da conta: `founder@mdmv.com.br`; login local com esse e-mail e a senha temporária retornou **200** e emitiu `session_token`. `luis.granja@mdmv.com.br` não é o e-mail persistido.
- First Seed Journey: não aparece na página inicial (`grep -c "Primeira configuração" = 0`); `bootstrap/status` → `available=false`.
- Nenhuma alteração de código; apenas diagnóstico e recomendação de uso/rotação da credencial temporária.

## Estado verificado — 2026-11-21 (roteiro de staging + ciclo 102)

- PR #342 (roteiro de testes em staging zerado) mesclado em `dev` às 22:15:32Z; nenhum PR aberto. Gate do alvo PASS (10 legs / 77 pisos) antes e depois do ciclo 102.
- Roteiro executado em staging local zerado (URLs/credenciais do staging real não entregues — **[NV]** no FQDN): cenários 0–5, 7, 9 e verificações de API para 10/11. Itens 6, 8 e 12 permanecem **[NV]** por ausência de fixture/UI/comandos de reset.
- Ciclo 102 corrigiu o escopo de tarefas por workspace: `specs/102-task-workspace-scope` (spec/plan/tasks/analyze/converge), `.specify/assessments/102...` (go), `.specify/validations/102.../validate.md` (R4 APROVADO), `.specify/releases/102.../release.md` (R7), `docs/governance/2026-11-21-102-task-workspace-scope.md`.
- Verificação: Vitest 45/45, fmt/check/clippy/svelte-check/lint/build exit 0; API e UI medidas ao vivo em navegador real (headless Chromium), com capturas em `/tmp/flora-qa-*`.
- Dívida restante: identidade do usuário hardcoded na navegação/chat; próximo candidato do BLOCO 5.

## Estado verificado — 2026-11-21 (ciclo 103 e merge 102)

- PR #343 (ciclo 102) mesclado em `dev` às 23:03:13Z (`adec2d32`); PR #342 mesclado às 22:15:32Z (`ae8632e10`). Nenhum PR aberto.
- Ciclo 103 corrigiu RBAC de `POST /api/v1/workspaces`: papel carregado no tenant da sessão, regra `WorkspaceWrite|WorkspaceAdmin`, 403 opaco; Admin preservado. Artefatos em `specs/103-workspace-create-rbac`, `.specify/assessments/103...`, `.specify/validations/103.../validate.md` (R4 APROVADO), `.specify/releases/103.../release.md` (R7), `docs/governance/2026-11-21-103-workspace-create-rbac.md`.
- Gates: `check_gate_integrity.py` PASS (10 legs / 77 pisos), fmt/check/clippy exit 0, 2 testes unitários do helper RBAC, medição HTTP ReadOnly=403/Admin=201.
- Roteiro: item 8 depende de `FLORA_STORAGE__LOCAL_PATH` gravável; item 6 (DMs) é placeholder; itens 6/8 UI/12 seguem **[NV]** no staging real.

## Estado verificado — 2026-11-21 (ciclo 104 e merge 103)

- PR #344 (ciclo 103) mesclado em `dev` às 23:14:46Z (`70babde31`); PR #343 mesclado às 23:03:13Z (`adec2d32`). Nenhum PR aberto.
- Ciclo 104: e-mail real da sessão exibido na navegação via `emailFromToken` (fail-closed) + `$derived`; 7 testes novos (49/49 no total), check/lint ok, medição em navegador real.
- Artefatos: `specs/104-session-identity/*`, `.specify/assessments/104-session-identity/*`, `.specify/validations/104-session-identity/validate.md` (R4 APROVADO), `.specify/releases/104-session-identity/release.md` (R7), `docs/governance/2026-11-21-104-session-identity.md`.
- Dívidas: autoria no chat, DMs placeholder, UI de arquivos ausente; **[NV]** no staging real e no CI remoto.

### Correção de contagem — 2026-11-21 (append-only)

- A nota acima registrou "7 testes novos" no ciclo 104. O correto é **4 testes novos** (arquivo `tests/unit/jwt.test.ts`, 4 blocos `it`): o total do projeto passou de 45 para 49. Os "7" citados eram casos dentro de um único bloco, não testes.

## Estado verificado — 2026-11-22 (ciclo 105)

- Ciclo 105 expôs a UI de arquivos: rota `/files`, link na navegação, limite 10 MiB coerente com o Seed e download na origem da API. Gate PASS (10 legs / 77 pisos), Vitest 50/50, check/lint ok, validação em navegador real (upload válido e limite rejeitado em pt-BR).
- Artefatos: `specs/105-files-ui/*`, `.specify/assessments/105-files-ui/*`, `.specify/validations/105-files-ui/validate.md` (R4 APROVADO), `.specify/releases/105-files-ui/release.md` (R7), `docs/governance/2026-11-22-105-files-ui.md`.
- **[NV]**: staging real, CI/merge/deploy do PR 105, lista após reload e clique final no download.

## Estado verificado — 2026-11-22 (assessment multiagente)

- Assessment `avaliacao-arquitetura-multiagente-flora`: 9 eixos pesquisados com fontes primárias em pt-BR/en (zh-Hans secundário; es/fr/de/ja **[NV]**), 152 decisões ADAPT/ADOPT/DEFER/AVOID/REJECT, veredito GO documental.
- Nenhuma implementação autorizada por este assessment; próximos ciclos devem tratar decisões ADOPT/ADAPT individualmente com gates e PR próprio.
- Dois eixos não entregues por rate-limit de busca web estão marcados **[NV]**; não há pretensão de cobertura integral do PDF.

## Estado verificado — 2026-11-22 (ciclo 106)

- D15 concluído: Flora emite `VerificationReceipt` com HMAC canônico e vetor do validador Python reproduzido (2 testes); fmt/check/clippy/gate exit 0.
- Artefatos: `specs/106-hitl-receipt-port/*`, bug `d15-*`, R4 APROVADO, R7, `docs/governance/2026-11-22-106-hitl-receipt-port.md`.
- **[NV]**: round-trip ao vivo, transporte e credenciais; restam D11 e o ADR Zitadel/passkey do INBOX.

## Estado verificado — 2026-11-22 (ciclo 107)

- D11 concluído: wildcard restrito a Admin/Owner e one-shot com marcador persistente; 13+4 contratos DB e 70 testes unitários passaram; gate PASS (10 legs / 77 pisos).
- Artefatos: `specs/107-wildcard-one-shot/*`, bug `d11-*`, ADR 0007, R4 APROVADO, R7, `docs/governance/2026-11-22-107-wildcard-one-shot.md`.
- **[NV]**: staging, credenciais e restart; resta o ADR Zitadel/passkey do INBOX.

## Estado verificado — 2026-11-22 (fechamento do INBOX)

- ADR 0008 registra o deferimento de Zitadel/passkey com quatro gates de reentrada e sem promessa de não-repúdio.
- INBOX do SE integralmente atendido: recebimento confirmado, D15 e D11 implementados e mesclados, MINOR documentado.

## Estado verificado — 2026-11-22 (ciclo 108)

- F7 concluído: quatro proptests em `flora-core`, 55 testes e 500 casos por propriedade, gate PASS (10 legs / 77 pisos).
- Artefatos: `specs/108-proptest-invariants/*`, R4 APROVADO, R7, `docs/governance/2026-11-22-108-proptest-invariants.md`.

## Estado verificado — 2026-11-22 (ciclo 109)

- F10 concluído: template de Briefing de Compreensão e nota de governança; gate PASS (10 legs / 77 pisos), diff limpo.
- Artefatos: `specs/109-comprehension-briefing/*`, R4 APROVADO, R7, `docs/governance/2026-11-22-briefing-compreensao.md`.

## Estado verificado — 2026-11-22 (assessment 11 eixos)

- Auditoria/imutabilidade e alternativas/premissas entregues: 11 eixos, 188 decisões, nenhum gate/código/ADR alterado.

## Estado verificado — 2026-11-22 (ciclo 110)

- F6 concluído: piloto de mutação revelou bug real de dedup em `Role::add_permission`; 42 mutantes medidos, 56 testes, gate PASS (10 legs / 77 pisos).
- Artefatos: `specs/110-mutation-pilot/*`, R4 APROVADO, R7, `docs/governance/2026-11-22-110-mutation-pilot.md`.

## Estado verificado — 2026-11-22 (ciclo 111)

- F9 entregue: axe-core em testes e2e de `/tasks` e `/channels`; nenhum required check alterado.
- Verificado: `bun run check` 0 erros, prettier OK, gate PASS (10 legs / 77 pisos).
- **[NV]**: execução local do e2e bloqueada por RAM; CI advisory decide. Artefatos: `specs/111-wcag-axe/*` e `docs/governance/2026-11-22-111-wcag-axe.md`.

- Achados reais do CI: `button-name`, `color-contrast`, `document-title`; registrados como bugs e varredura tornada informativa, sem desativar regras.

## Estado verificado — 2026-11-22 (ciclo 112)

- R5 conclui BUG-111-01/02/03: nomes acessíveis, contraste ≥4,5:1 e `<title>`; nenhuma regra axe desativada.
- Verificado localmente: prettier OK, `bun run check` 0 erros, gate PASS (10 legs / 77 pisos).
- **[NV]**: CI/advisory e ACR pendentes; artefatos em `specs/112-wcag-fixes/*` e `docs/governance/2026-11-22-112-wcag-fixes.md`.

## Estado verificado — 2026-11-22 (ciclo 113)

- Inventário de bugs atualizado: D15 e OIDC com evidência local; WCAG-111 com evidência de CI remoto (PR #370).
- Testes focados: D15 2 passed, OIDC 1 passed; gate PASS (10 legs / 77 pisos).
- **[NV]**: produção/IdP/staging; artefatos em `specs/113-bug-status/*`.

## Estado verificado — 2026-11-22 (ciclo 114; append-only)

- **Entrega (`400/625`)**: `a11yAudit.ts` + TDD (`a11yAudit.test.ts` 3/3 passed); correções WCAG 2.2 AA em `/files` (`FileUpload.svelte` `aria-label` + `text-red-700 dark:text-red-400`, `FilePreview.svelte` `aria-hidden="true"` + `text-blue-700 underline hover:text-blue-800 dark:text-blue-400`, `pt-BR.ts` `'file.selectInput'`); `auditAccessibility` em `seed-flow.e2e.ts` passou a afirmar zero violações (`expect(findings, summary).toEqual([])`) e audita `/files` (Passo 5).
- **Evidência local**: `svelte-check` 0 erros/0 avisos; `prettier --check . && eslint .` exit 0; Vitest `server` 15 arquivos / 53 testes passed; `vite build` exit 0; `check_gate_integrity.py` PASS (4 required checks, 10 legs / 77 pisos); `git diff --check` limpo.
- **Contagens (`find`)**: `specs/` 104 dirs (556 arquivos), `.specify/assessments/` 102 (428), `.specify/validations/` 100 (106 pré-`evidence.md`), `.specify/releases/` 100 (100), `.specify/bugs/` 8 (26), `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148), `docs/adr/` 8.
- **R6 / Artefatos**: issues `#373`..`#377`; `specs/114-wcag-ci-guard/*`, `.specify/validations/114-wcag-ci-guard/{test-roadmap,validate}.md`, `.specify/releases/114-wcag-ci-guard/release.md`, `docs/governance/2026-11-22-114-wcag-ci-guard.md`.
- **[NV]**: CI remoto (`e2e-browser` e required checks), ACR independente, modo escuro em navegador real, staging real e deploy em produção.

## Estado verificado — 2026-11-23 (ciclo 115; append-only)

- **Entrega (`400/625`)**: exposto `GET /api/v1/files?workspace_id=<uuid>[&limit=<n>]` (`flora-api/src/routes/files.rs`) com verificação explícita `ensure_member` + `ensure_workspace_in_org`; contrato DB `db_list_files_scoped_to_workspace_and_org` (`flora-tests/src/contract/files.rs`) e elevação em lockstep `files: 6 -> 7` (78 total); front-end `/files` persistente após reload e troca de workspace (`filesQueryPath`, `FileStore` TDD 4/4, `fileStore.clear()` + `loadSeq`, `pt-BR.ts`, E2E `t['files.empty']`).
- **Evidência local (`task-402`)**: `cargo fmt` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` 0 erros; `cargo test -p flora-api files::tests` `2 passed`; `check_gate_integrity.py` PASS (4 required checks, 10 legs / 78 pisos); `git diff --check` limpo; `svelte-check` 0/0; `prettier`/`eslint` exit 0; Vitest `server` `16 passed` / `58 passed`; `vite build` `31.56s`.
- **Contagens (`find`)**: `specs/` 105 dirs (562 arquivos), `.specify/assessments/` 103 (433), `.specify/validations/` 101 (109 pré-`evidence.md`), `.specify/releases/` 101 (101), `.specify/bugs/` 8 (26), `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148), `docs/adr/` 8.
- **R6 / Artefatos**: issues `#379`..`#383`; `specs/115-files-list-persistence/*`, `.specify/validations/115-files-list-persistence/{test-roadmap,validate}.md`, `.specify/releases/115-files-list-persistence/release.md` (`0.7.16 -> 0.8.0`), `docs/governance/2026-11-22-115-briefing-compreensao.md`, `docs/governance/2026-11-22-115-files-list-persistence.md`.
- **[NV]**: CI remoto (`db-tests`, `e2e-browser`), ACR independente, modo escuro em navegador real, staging real e deploy em produção.

## Estado verificado — 2026-11-23 (ciclo 116; append-only)

- **Entrega (`240/625`)**: lookup em lote `UserRepository::find_by_ids` (`WHERE id = ANY($1)`), função `resolve_sender_name` e enriquecimento aditivo (`sender_name`, `sender_avatar_url`) em `MessageResponse`/`MessageEventPayload` (`channels.rs`, `realtime.rs`, `websocket.rs`); contrato `db_messages_include_author_display_name_across_post_list_and_catchup` com trava lockstep `messaging: 4 -> 5` (79 total); `chatAuthor.ts` em TDD (`chatAuthor.test.ts` 4/4), preservação de autoria em `MessageStore.upsertMessage`, `ChatLayout.svelte` com nomes/iniciais reais + `loadSeq` + `aria-label`, e `seed-flow.e2e.ts` Passo 3 validando `'Alice Admin'` / `'Bob Builder'`.
- **Evidência local (`task-637` + `task-673`)**: `cargo fmt` exit 0; `clippy -D warnings` 0 erros; `cargo test --workspace` (`flora-api` 44, `flora-core` 35+21, `flora-tests` 36/79 ignored); `check_gate_integrity.py` PASS (4 required checks, 10 legs / 79 pisos); `git diff --check` limpo; `svelte-check` 0/0; `prettier`/`eslint` exit 0; Vitest `server` `17 passed (17)` / `64 passed (64)`; `vite build` `26.46s`.
- **Contagens (`find`)**: `specs/` 106 dirs (568 arquivos), `.specify/assessments/` 104 (438), `.specify/validations/` 102 (112 pré-`evidence.md`), `.specify/releases/` 102 (102), `.specify/bugs/` 8 (26), `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148), `docs/adr/` 8.
- **R6 / Artefatos**: issues `#385`..`#389`; `specs/116-chat-author-identity/*`, `.specify/validations/116-chat-author-identity/{test-roadmap,validate}.md`, `.specify/releases/116-chat-author-identity/release.md` (`0.8.0 -> 0.9.0`), `docs/governance/2026-11-23-116-briefing-compreensao.md`, `docs/governance/2026-11-23-116-chat-author-identity.md`.
- **[NV]**: CI remoto (`db-tests`, `e2e-browser`), ACR independente, entrega WS multi-usuário ao vivo no E2E, modo escuro real e staging/produção.

## Estado verificado — 2026-11-23 (ciclo 117; append-only)

- **Entrega (`240/625`)**: escopo explícito por organização (`ensure_member` + filtro `(user_id, organization_id)` + fail-closed `404` cross-org), exposição de `target_url` e `POST /api/v1/notifications/read-all` (`repository.rs`, `notification_repository.rs`, `notifications.rs` + 2 testes unitários); contrato `db_notifications_org_scoped_target_url_and_read_all` com trava lockstep `notifications: 5 -> 6` (80 total); `NotificationItem`/`ApiNotification`/`toNotification`, `notifications.ts` e `NotificationStore.svelte.ts` em TDD `RED -> GREEN`; rota `/notifications`, badge reativo na sidebar, remoção de atalhos placeholder (`/dms` e drawer vazio de IA), `/dms` honesto e Passos 6 e 7 em `seed-flow.e2e.ts`.
- **Evidência local e CI (`task-199`, `task-222`, `task-331`, `task-496`, `45174768424`, `45174768337`, ACR `dfa9e102`)**: `cargo fmt` exit 0; `clippy -D warnings` 0 erros; `cargo test --workspace` (`flora-api` 46, `flora-core` 35+21, `flora-tests` 36/80 ignored); `check_gate_integrity.py` PASS (4 required checks, 10 legs / 80 pisos); `svelte-check` 0/0; `prettier`/`eslint` exit 0; Vitest `server` `18 passed (18)` / `71 passed (71)`; `vite build` `25.33s`; CI remoto `db-tests` `80/80` (`notifications: 6/6`), `e2e-browser` `4 passed` + WCAG `sem achados`, ACR `APROVADO`.
- **Contagens (`find`)**: `specs/` 107 dirs (573 arquivos), `.specify/assessments/` 105 (443), `.specify/validations/` 103 (116 com `evidence.md`), `.specify/releases/` 103 (103), `.specify/bugs/` 8 (26), `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148), `docs/adr/` 8.
- **R6 / Artefatos**: issues `#391`..`#395`; PR `#396`; `specs/117-notifications-ui-and-honest-navigation/*`, `.specify/validations/117-notifications-ui-and-honest-navigation/{test-roadmap,validate,evidence}.md`, `.specify/releases/117-notifications-ui-and-honest-navigation/release.md` (`0.9.0 -> 0.10.0`), `docs/governance/2026-11-23-117-briefing-compreensao.md`, `docs/governance/2026-11-23-117-notifications-ui-and-honest-navigation.md`.
- **[NV]**: tema escuro real e staging/produção externos.

## Estado verificado — 2026-11-23 (ciclo 118; append-only)

- **Entrega (`2000/3125`, fecha `BF-01`)**: `VerifiedOidcIdentity` e `exchange_code_and_verify_id_token` em `flora-api/src/oidc.rs` (com testes assimétricos `EdDSA` e SSRF `jwks_uri`), endurecimento `401` em `flora-api/src/routes/auth.rs` (conta desativada e conflito de `oidc_subject`), servidor local `MockOidcIdpServer` em `flora-tests/src/oidc_mock.rs` (`Ed25519` + PKCE `S256`), substituição real de `registration.rs` e `2` contratos DB `db_oidc_callback_*` em `contract/auth.rs` com trava lockstep `auth: 23 -> 25` (`82` total).
- **Evidência local (`task-1190`)**: `cargo fmt` exit 0; `clippy -D warnings` 0 erros; `cargo deny check bans licenses sources` (`bans ok, licenses ok, sources ok`); `cargo test --workspace` (`flora-api` `48`, `flora-core` `35+21`, `flora-tests` `36/82 ignored`); `contract::auth::db_` `25 passed; 0 failed` em Postgres 18.7; `check_gate_integrity.py` PASS (4 required checks, 10 legs / 82 pisos).
- **Contagens (`find`)**: `specs/` `108` dirs (`578` arquivos), `.specify/assessments/` `106` (`448`), `.specify/validations/` `104` (`119`), `.specify/releases/` `104` (`104`), `.specify/bugs/` `8` (`26`), `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`), `docs/adr/` `8`.
- **R6 / Artefatos**: issues `#399`..`#402`; `specs/118-oidc-callback-mock-idp-exchange/*`, `.specify/validations/118-oidc-callback-mock-idp-exchange/{test-roadmap,validate,evidence}.md`, `.specify/releases/118-oidc-callback-mock-idp-exchange/release.md` (`0.10.0 -> 0.10.1`), `docs/governance/2026-11-23-118-briefing-compreensao.md`, `docs/governance/2026-11-23-118-oidc-callback-mock-idp-exchange.md`.
- **[NV]**: CI remoto do PR 118, ACR independente, Zitadel externo real e staging/produção.


### Adendo Rodada 2 — Remediação ACR PR #403 (`task-1323`, 2026-11-23, append-only)

- **Correções**: `UserRepository::set_oidc_subject_if_absent`, exigência de `email_verified == Some(true)`, `oidc_http_client()` (`Policy::none()`, `5s`/`10s`), checagem de `issuer` no Discovery, `validate_jwks_uri` estrita (`url::Host`), sanitização de `Error::OidcProvider`, limpeza de `base64` em `flora-tests/Cargo.toml` e testes extras em `oidc.rs` (`9/9`), `registration.rs` e `contract/auth.rs`.
- **Verificação (`task-1323`)**: `fmt`/`clippy -D warnings`/`cargo deny` exit `0`; `cargo test --workspace` (`flora-api` `50`, `flora-core` `35+21`, `flora-tests` `36/82 ignored`); `contract::auth::db_` **`25 passed; 0 failed`** (`77.95s`); `check_gate_integrity.py` PASS (`82` pisos). **[NV]**: ACR Rodada 2, CI remoto do novo commit e Zitadel externo real.


## Estado verificado — 2026-11-24 (ciclo 119; append-only)

- **Entrega (`1280/3125`, UI CRUD RBAC de `BF-02` concluída)**: `RoleItem`, `utils/roles.ts`, `api/roles.ts`, `RoleStore.svelte.ts` (TDD `9/9` em `roles.test.ts`), `RoleManager.svelte` + `pt-BR.ts` montado em `/settings`, correção WCAG `:root --primary`/`--ring` (`152 76% 25%`, `5.85:1` em tema claro mantendo `.dark`) e Passo 9 E2E em `seed-flow.e2e.ts` (`.dark` + claro, `POST 201`, `page.reload()`, `PATCH 200`, `DELETE 204`). Permanece em aberto no backlog de membros a atribuição de papéis a membros (`member:*` / UI de membros), além de `BF-03` e `BF-04`.
- **Evidência local (`[EV]`, `task-1679`, `task-1692` sobre `github/dev@42c38bf52`)**: `bun run check` (`0/0`), `bun run lint` (exit `0`), `bun run test:unit -- --run --project server` (`19` arquivos / `80` testes), `vite build` (`15.92s`), `check_gate_integrity.py` (`PASS`, `82` pisos), `check_deploy_workflows.py` + `--self-test` (`PASS`), `bun run test:e2e` (**`4 passed (59.9s)`**, **`14/14` WCAG 2.2 AA: `sem achados`**) e capturas publicadas em <https://gist.github.com/lfgranja/6cef0d5c451c7050df6fa80aa2489468>.
- **Contagens (`find`)**: `specs/` `109` dirs (`583` arquivos), `.specify/assessments/` `107` (`453`), `.specify/validations/` `105` (`122`), `.specify/releases/` `105` (`105`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **R6 / Artefatos**: issues `#405`..`#408`; `specs/119-rbac-roles-admin-ui/*`, `.specify/validations/119-rbac-roles-admin-ui/{test-roadmap,evidence,validate}.md`, `.specify/releases/119-rbac-roles-admin-ui/release.md` (`0.10.1 -> 0.11.0`), `docs/governance/2026-11-23-119-briefing-compreensao.md`, `docs/governance/2026-11-23-119-rbac-roles-admin-ui.md`.
- **[NV]**: CI remoto do PR em `dev`, ACR independente, promoção `dev -> main` e staging/produção.


## Estado verificado — 2026-11-24 (ciclo 120; append-only)

- **Entrega (`2000/3125`, `BF-03 -> fechado`)**: mapeamento `Error::ServiceUnavailable` → `503` sanitizado (`flora-core/src/error.rs`), rota RBAC `POST /api/v1/hitl/receipts` (`flora-api/src/routes/{hitl.rs,mod.rs}`) com `#[serde(deny_unknown_fields)]`, `operator_id` exclusivo da sessão e `3` testes unitários, mais `3` contratos PostgreSQL 18 (`flora-tests/src/contract/hitl.rs`) com trava lockstep `hitl: 3` (`82 -> 85`).
- **Evidência local (`[EV]`, `task-1870`, `task-1883` sobre `github/dev@e47983874`)**: `TDD RED` (`3 failed`, `404`) → GREEN: `cargo fmt` exit `0`, `clippy --all-targets -- -D warnings` `0` erros, `cargo deny` (`bans ok, licenses ok, sources ok`), `cargo test --workspace` (`flora-api` `53`, `flora-core` `36+21`, `flora-tests` `36/85 ignored`), `check_gate_integrity.py` (`PASS`, `85` pisos), `check_deploy_workflows.py` + `--self-test` (`PASS`), e `contract::hitl::db::db_` **`3 passed; 0 failed`** (`1.11s` em PG 18.7).
- **Contagens (`find`)**: `specs/` `110` dirs (`588` arquivos), `.specify/assessments/` `108` (`458`), `.specify/validations/` `106` (`125`), `.specify/releases/` `106` (`106`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **R6 / Artefatos**: issues `#411`–`#413`; `specs/120-hitl-receipt-http-endpoint/*`, `.specify/validations/120-hitl-receipt-http-endpoint/{test-roadmap,evidence,validate}.md`, `.specify/releases/120-hitl-receipt-http-endpoint/release.md` (`0.11.0 -> 0.12.0`), `docs/governance/2026-11-24-120-briefing-compreensao.md`, `docs/governance/2026-11-24-120-hitl-receipt-http-endpoint.md`.
- **[NV]**: CI remoto do PR em `dev`, ACR independente, promoção `dev -> main` e staging/produção.


## Estado verificado — 2026-11-24 (ciclo 121; append-only)

- **Entrega (`1500/3125`, `BF-04 -> fechado`)**: utilitários `utils/theme.ts` (`flora.theme`) + `ThemeStore.svelte.ts` (Svelte 5 Runes, TDD `4/4` em `theme.test.ts`), componente acessível `ThemeSelector.svelte` em `/settings` + chaves `pt-BR.ts`, ajuste WCAG `:root --destructive` (`0 84.2% 40%` mantendo `.dark`), polimento `RoleManager.svelte` e Passo 9 E2E interativo (`Claro`/`Escuro` + `page.reload()`).
- **Evidência local (`[EV]`, `task-2015`, `task-2049`, `task-2063` sobre `github/dev@2ff91e229`)**: `TDD RED` (`exit 1`) → `bun run check` (`0/0`), `bun run lint` (`exit 0`), Vitest `server` (`20` arquivos / `84` testes), `vite build` (`1m 2s`), `check_gate_integrity.py` (`PASS`, `85` pisos intactos), `check_deploy_workflows.py` + `--self-test` (`PASS`), `bun run test:e2e` (**`4 passed (1.4m)`**, **`14/14` WCAG 2.2 AA: `sem achados`**) e capturas publicadas em <https://gist.github.com/lfgranja/62253fe7a30a00b665e8277ae7b719cf>.
- **Contagens (`find`)**: `specs/` `111` dirs (`593` arquivos), `.specify/assessments/` `109` (`463`), `.specify/validations/` `107` (`128`), `.specify/releases/` `107` (`107`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **R6 / Artefatos**: issues `#415`–`#418`; `specs/121-settings-theme-selector/*`, `.specify/validations/121-settings-theme-selector/{test-roadmap,evidence,validate}.md`, `.specify/releases/121-settings-theme-selector/release.md` (`0.12.0 -> 0.13.0`), `docs/governance/2026-11-24-121-settings-theme-selector.md`.
- **[NV]**: CI remoto do PR em `dev`, ACR independente, promoção `dev -> main` e staging/produção.


## Estado verificado — 2026-11-24 (ciclo 122; append-only)

- **Entrega (`BF-02 -> fechado`)**: `MembershipRepository::update_role` atômico (`flora-core`), `GET/POST /api/v1/roles/members`, hardening de `assign_role`/`revoke_role` (`403` auto-rebaixamento/auto-revogação, `409` papel divergente, `#[serde(deny_unknown_fields)]`) em `flora-api/src/routes/rbac.rs`, `+2` contratos PG 18 (`rbac: 3 -> 5`, lockstep `85 -> 87`), `OrganizationMemberItem` + `utils/members.ts` + `api/roles.ts` (`encodeURIComponent`) + `MemberStore.svelte.ts` (`5/5` TDD) + `MemberManager.svelte` + `pt-BR.ts` em `/settings` e Passo 10 E2E (`seed-flow.e2e.ts`).
- **Evidência local (`[EV]`, `task-2207`, `task-2234`, `task-2283`, `task-2315`, `task-2376`)**: `fmt`/`clippy`/`deny`, `cargo test --workspace` (`flora-api 55`, `flora-core 36+21`, `flora-tests 36/87`), `contract::rbac::db::db_` **`5/5`**, `check_gate_integrity.py` (`PASS`, **`87` pisos**), `check_deploy_workflows.py` (`PASS`), `bun run check` (`0/0`), `bun run lint` (`exit 0`), Vitest `server` (`21/21` / `89/89`), `vite build` (`1m 20s`), `bun run test:e2e` (**`4 passed (37.5s)`**, **`15/15` WCAG 2.2 AA: `sem achados`**) e capturas em <https://gist.github.com/lfgranja/2458075a6526da72fd23bd43cf9f2fda>.
- **Contagens (`find`)**: `specs/` `112` dirs (`598` arquivos), `.specify/assessments/` `110` (`468`), `.specify/validations/` `108` (`131`), `.specify/releases/` `108` (`108`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **R6 / Artefatos**: issues `#420`–`#423`; `docs/governance/2026-11-24-122-briefing-compreensao.md`, `specs/122-org-members-rbac-management/*`, `.specify/validations/122-org-members-rbac-management/*`, `.specify/releases/122-org-members-rbac-management/release.md` (`0.13.0 -> 0.14.0`).
- **[NV]**: CI remoto do PR em `dev`, ACR independente, promoção `dev -> main` e staging/produção.

## Estado verificado — 2026-11-25 (assessment Sanderson; append-only)

- **Entrega (documental, sem código)**: assessment `avaliacao-harness-sanderson-flora` com `intake.md`, `research.md`, `define.md`, `shape.md`, `decision.md` (`**Veredito: go**`), 34 decisões (ADOPT 5 / ADAPT 10 / DEFER 9 / AVOID 6 / REJECT 4), brief `docs/research/2026-11-24-sanderson-selfevolving-tools.md`, espelho `docs/governance/2026-11-25-avaliacao-harness-sanderson-flora.md` e roteiro/evidência em `.specify/validations/avaliacao-harness-sanderson-flora/`.
- **Pesquisa `[EV]`/fontes**: 18 investigações paralelas + síntese; 90 URLs primárias em `research.md`; legendas VTT do vídeo em inglês (00:10–56:17); cobertura idiomática real en+pt-BR com docs oficiais em es/fr/de/zh/ja; injeções em E2B docs, PR #410, A2UI e site zh registradas e ignoradas. Correções factuais: "~400 PRs" é inferência; 500k linhas é o último PR da migração Rust; AHP compõe ACP e gera schemas, não servidor.
- **Contagens (`find`) na worktree**: `specs/` 112 dirs (598 arquivos), `.specify/assessments/` 111 (473), `.specify/validations/` 109 (132), `.specify/releases/` 108 (108), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 138 `.md` na raiz sem `index.md` (150 no total com subpastas).
- **Verificação local ([EV])**: paths reais e dentro do repo, 5 artefatos não-vazios, `intake-structure: OK`, `decision-rows=34 invalid=0`, `verdict-go=True`, `git diff --check` sem saída. Resultado do gate determinístico e status remoto são registrados em `evidence.md` quando observados ao vivo; até então **[NV]**.
- **80/20**: sem candidato elegível em P01–P34. BUG-111-01/02/03, único gap com consumidor nomeado apontado pela pesquisa, já foi corrigido em `6288a8569` (ancestral de `github/dev`) `[EV]`. Demais propostas já cobertas, documentais ou incompatíveis com `debloat`/VPS barata.
- **[NV]**: CI/PR remoto, ACR, promoção `dev→main` e deploy; nenhum merge de `main`, auto-merge, force-push, credencial ou skill instalada. Trabalho alheio preservado.

### Suplemento — gate e ACR (2026-11-25T01:24Z, append-only)

- Gate determinístico na worktree isolada: 1ª execução FAIL por `/tmp` 100% (`cargo` rc=101, nenhum teste descoberto); 2ª com `TMPDIR` gravável **PASS**, `all 11 db contract floors intact (87 total)`, `GATE_RC=0` (01:10:15Z→01:23:42Z). Ambiente/local; checks remotos seguem **[NV]** até o head do PR.
- ACR independente (`research`): `changes_requested` com 1 HIGH (evidência de gate/PR não colada), 1 MEDIUM (contradição em autorizações) e 1 LOW (snapshot de status desatualizado); os três achados foram corrigidos em `evidence.md`, `decision.md` e no snapshot final antes do commit. Nenhum achado determinístico crítico.

## Estado verificado — 2026-11-25 (backfill de intake; append-only)

- **Entrega**: `intake.md` criado nos 13 assessments que tinham apenas `decision.md`: `040`, `041`, `042`, `086`–`095`. Cada arquivo segue o formato canônico de `/speckit.assess.intake` (título, Slug, Created, Source, Type, Idea as captured, Restated, Origin & Context, 5–7 `[NEEDS CLARIFICATION:]`), com conteúdo extraído de `decision.md` e `specs/<slug>/spec.md`. Nenhum veredito, spec, gate, CI ou código alterado.
- **Evidência local ([EV])**: `INTAKE_BACKFILL_OK 13/13`, tamanhos 2.269–2.936 bytes (`git show HEAD:<file> | wc -c`), `git diff --check` RC 0, paths reais e dentro da worktree. Roteiro em `.specify/validations/assess-intake-backfill-20261125/test-roadmap.md`.
- **[NV]**: gate remoto/CI, ACR e merge até observação ao vivo no head do PR; nenhum merge de `main`, deploy, auto-merge ou force-push. Trabalho alheio preservado.

### Suplemento — gate (2026-11-25T02:01Z, append-only)

- `[EV]` gate determinístico na worktree isolada: `gate-integrity: PASS`, 11 legs / 87 contratos, `GATE_RC=0` (01:51:56Z→02:01:29Z, `TMPDIR` gitignored). Checks remotos do PR seguem **[NV]** até observação ao vivo no head exato.

## Estado verificado — 2026-11-25 (backfill de research; append-only)

- **Entrega**: `research.md` criado em 13 assessments (`040`, `041`, `042`, `086`–`095`) e regularizado em outros 5 (`107`–`110`, `113`, antes com menos de 900 bytes/fora do formato). Todos seguem as 8 seções de `/speckit.assess.research`: Users & Demand, Prior Art, Market & Context, Data & Constraints, Evidence Against the Idea, Gaps & Open Questions, Sources (além de Slug/Created/confidence). Nenhum veredito, intake, spec, gate, CI ou código alterado.
- **Evidência local ([EV])**: `RESEARCH_BACKFILL_OK 18/18`; 7–13 fontes por arquivo; `Evidence Against` e `[NEEDS CLARIFICATION:]` presentes em todos; fatos antigos dos 5 arquivos regularizados preservados; `git diff --check` RC 0. Roteiro em `.specify/validations/assess-research-backfill-20261125/test-roadmap.md`.
- **[NV]**: gate remoto/CI, ACR e merge até observação ao vivo; nenhum merge de `main`, deploy, auto-merge ou force-push. Trabalho alheio preservado.

### Suplemento — gate (2026-11-25T02:29Z, append-only)

- `[EV]` gate determinístico na worktree isolada: `gate-integrity: PASS`, 11 legs / 87 contratos, `GATE_RC=0` (02:24:18Z→02:29:26Z, `TMPDIR` gitignored). Checks remotos do PR seguem **[NV]** até observação ao vivo no head exato.

## Estado verificado — 2026-11-25 (backfill de define; append-only)

- **Entrega**: `problem.md` canônico criado em 30 assessments sem `define.md`/`problem.md`, reescrito em 5 com artefato fino (`010`, `020`–`023`) e criado em 7 ao lado de `define.md` fino (`107`–`113`). Nenhum veredito, intake, research, spec, gate, CI ou código alterado; `define.md` dos 7 permanece intacto.
- **Evidência local ([EV])**: `DEFINE_BACKFILL_OK 42/42`; H1, Slug e 7 seções presentes; Users/Stakeholders, `baseline:` em Success Metrics, Cost of Inaction e `[NEEDS CLARIFICATION:]` em todos; `git diff --check` RC 0. Roteiro em `.specify/validations/assess-define-backfill-20261125/test-roadmap.md`.
- **[NV]**: gate remoto/CI, ACR e merge até observação ao vivo; nenhum merge de `main`, deploy, auto-merge ou force-push. Trabalho alheio preservado.

### Suplemento — gate (2026-11-25T03:33Z, append-only)

- `[EV]` gate local: 1ª tentativa FAIL por `aws-lc-sys` SIGABRT sob pressão de memória; 2ª FAIL por ENOSPC em `chrono-tz` (btrfs metadata cheio); 3ª **PASS** após `cargo clean` no target da worktree e `CARGO_BUILD_JOBS=2` — `gate-integrity: PASS`, 11 legs / 87 contratos, `GATE_RC=0` (03:18:11Z→03:32:52Z). Nenhuma mudança de código; detalhes em `evidence.md`.

## Estado verificado — 2026-11-25 (backfill de concept; append-only)

- **Entrega**: `concept.md` canônico em 54 assessments — 30 novos, 2 reescritos (`010`, `020`) e 22 criados ao lado de `shape.md` fino. Cada arquivo traz 2–3 opções (Sketch/Appetite/Trade-offs/Rabbit holes), Recommendation ligada a goals/métricas, Out of Scope e Assumptions to Validate. `shape.md`/`define.md` antigos intactos. Como `116` não tinha `problem.md`, o equivalente local `define.md` foi usado para gerar o pré-requisito canônico.
- **Evidência local ([EV])**: `SHAPE_BACKFILL_OK 54/54`, 3 opções por arquivo, 15 `problem.md` de pré-requisito presentes (`116` + 14 do `048`–`066`), `git diff --check` RC 0; gate determinístico `PASS` (`87` pisos, `GATE_RC=0`, 03:50:13Z→04:00:27Z, após `cargo clean` no target da worktree). Roteiro/evidência em `.specify/validations/assess-shape-backfill-20261125/`.
- **[NV]**: checks remotos/ACR/merge até observação ao vivo; PR #410 foi mesclado por `lfgranja` às 02:56:17Z, não por esta sessão. Nenhum merge de `main`, deploy, auto-merge ou force-push executado aqui.

## Estado verificado — 2026-11-25 (revisita de decide; append-only)

- **Entrega**: 62 `decision.md` reescritos no formato canônico de `/speckit.assess.decide` (scorecard de 6 critérios, Verdict, racional e handoff). Todos os vereditos históricos `go` foram preservados; nenhuma mudança de veredito. Como `114` e `115` tinham apenas `define.md`/`shape.md`, seus `problem.md` e `concept.md` canônicos foram criados como pré-requisitos.
- **Evidência local ([EV])**: `DECIDE_REVISIT_OK 62/62`, `verdicts {'go': 62}`, `git diff --check` RC 0; gate determinístico `PASS` (`87` pisos, `GATE_RC=0`, 04:38:21Z→04:48:58Z, após `cargo clean`). Roteiro/evidência em `.specify/validations/assess-decide-revisit-20261125/`.
- **[NV]**: checks remotos/ACR/merge até observação ao vivo; PR #410 mesclado por `lfgranja` às 02:56:17Z, não por esta sessão. Nenhum merge de `main`, deploy, auto-merge ou force-push executado aqui.

## Estado verificado — 2026-11-25 (canonicalização final de decide; append-only)

- **Entrega**: os 42 `decision.md` restantes foram reescritos com scorecard canônico, completando 111/111 assessments normalizados. Todos os vereditos históricos `go` foram preservados; matriz P01–P34 e contagens do Sanderson e os 188 IDs do assessment de arquitetura multiagente foram mantidos.
- **Evidência local ([EV])**: `FINAL_DECIDE_OK 42/42`, `ALL_CANONICAL 111/111`, `git diff --check` RC 0. Gate/CI remoto em verificação neste ciclo; roteiro em `.specify/validations/assess-decide-final-20261125/`.
- **[NV]**: gate remoto, ACR e merge até observação ao vivo; PR #410 mesclado por `lfgranja`, não por esta sessão. Nenhum merge de `main`, deploy, auto-merge ou force-push executado aqui.

### Suplemento — gate (2026-11-25T05:29Z, append-only)

- `[EV]` gate determinístico: primeira execução excedeu 1200 s durante compilação (sem `GATE_RC`); segunda com target aquecido **PASS** — `gate-integrity: PASS`, 11 legs / 87 contratos, `GATE_RC=0` (05:26:55Z→05:29:02Z). Nenhuma mudança de código; detalhes em `evidence.md`.

## Ciclo 123 — download autenticado em /files (2026-11-25, append-only)

- **Âncora**: `session_title` = `flora - corrige download autenticado de arquivos em /files`; branch `fix/123-authorized-file-download`; base `github/dev@74f1eda10b17`. Critério 80/20 `impacto5 × confiança5 × fechamento4 × esforço⁻¹4 × risco⁻¹4 = 1600/3125` — CORREÇÃO `BF-07`, consumidor = membro autenticado em `/files`.
- **Entrega**: `ApiClient.downloadBlob` envia Bearer e trava sessão em 401; `FilePreview` troca `<a>` por botão com object URL e alerta pt-BR via `apiErrorMessage`; nova chave `file.downloadFailed`; teste unitário (2 casos) e Passo 5c no E2E; bug flow em `.specify/bugs/authorized-file-download-401/`; `.gitignore` passa a ignorar artefatos Playwright.
- **Evidência local ([EV])**: `bun run check` 4902 arquivos/0 erros; `bun run lint` exit 0; Vitest 2/2; `check_gate_integrity.py` PASS (87 pisos, 05:48:17Z→06:03:01Z); `git diff --check` RC 0.
- **Bloqueio registrado**: E2E local `evidence_status: blocked` após três tentativas (webServer 120 s; migration checksum em `:5432`; `CI=true`/porta ocupada; 900 s sem assertion). `e2e-browser` é advisory; required checks remotos são a autoridade de merge. Automação de provisionamento E2E (PG18 fresco + `dev-mint` pré-compilado + reuse) vai como próximo passo ao SWE. Detalhes em `.specify/validations/123-authorized-file-download/evidence.md`.
- **[NV]**: CI remoto, ACR e merge até observação ao vivo; nenhum merge de `main`, deploy, auto-merge ou force-push executado por esta sessão.

## Ciclo 124 — exclusão de arquivos em /files (2026-11-25, append-only)

- **Âncora**: `session_title` = `flora - exclusao de arquivos em /files`; branch `fix/124-file-delete-ui`; base `github/dev@cab1cab8ed74`. Critério 80/20 `impacto4 × confiança5 × fechamento4 × esforço⁻¹3 × risco⁻¹3 = 720/3125` — IMPLEMENTAÇÃO residual de P0 “arquivos básicos”, consumidor = dono do arquivo em `/files`.
- **Entrega**: ação “Excluir” com confirmação inline acessível em `FilePreview`; callback `handleDeleted` em `+page.svelte` remove o item do `FileStore` somente após `204`; chaves pt-BR `file.delete*`/`files.deleted`; Passo 5d no smoke E2E. Backend, migrations, gate e required checks inalterados.
- **Evidência local ([EV])**: `bun run check` 4902 arquivos/0 erros; `bun run lint` exit 0; `check_gate_integrity.py` PASS (87 pisos, 07:03:50Z→07:15:40Z); `git diff --check` RC 0. Roteiro/evidência em `.specify/validations/124-file-delete-ui/`.
- **[NV]/bloqueios**: contrato DB não reexecutado localmente (checksum antigo em `:5432`) e E2E local não repetido após as três falhas do ciclo 123; `db-tests`/`e2e-browser` remotos são a autoridade e serão colados no PR. PR #433 (`dev→main`) permanece escalado ao SWE; nenhum merge de `main`, deploy, auto-merge ou force-push executado por esta sessão.

### Resultado — ciclo 124 (2026-11-25T07:38Z, append-only)

- `[EV]` PR #435 mesclado em `dev` (`bfc51d100317`, 07:37:25Z); required checks e `e2e-browser` remoto SUCCESS no head `40d299e246` ([run](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/45568843684/job/139050220020)). ACR `correct`, 3 P3 corrigidos. E2E local `blocked`; automação de provisionamento segue como pendência ao SWE. PR #433 (`dev→main`) segue escalado; nenhum merge de `main`/deploy executado por agente.

## Ciclo 125 — revalidação de sessão no WebSocket (2026-11-25T08:09Z, append-only)

- **Âncora**: `session_title` = `flora - revalidacao de sessao no websocket`; branch `fix/125-ws-session-revalidation`; base `github/dev@4f619cb28e8d`; critério `4 × 3 × 3 × 3 × 4 = 432/3125` (STATE.md:1377-1383). Consumidor = membro com `/api/v1/ws` aberto cuja sessão é revogada por logout/rebaixamento.
- **Entrega**: `verify_ws_session` público usa `verify_bearer_token` e compara user/org; `websocket_handler` retém o token e o passa a `handle_socket`; revalidação TTL de 30 s (`std::time`) antes de ações do cliente (Ping exceto) e antes do fanout do hub; `401` envia `Error{SESSION_INVALID}` + `Close(1008)` e encerra o loop, enquanto `500` apenas loga e preserva o socket; token nunca é logado. Novo contrato DB `db_ws_revoked_after_connect_rejected`; piso `websocket` 8→9 em lockstep (`check_gate_integrity.py`/`rust.yml`). Nenhum frontend, migration, ADR, constituição ou credencial tocado.
- **Evidência local ([EV])**: `rustfmt --edition 2024 --check` nos dois arquivos Rust RC 0; `git diff --check` RC 0; exatamente 8 paths do ciclo. Roteiro/evidência em `.specify/validations/125-ws-session-revalidation/`.
- **[NV]**: contrato DB não executado neste worker (requer Postgres); gate agregado e required checks remotos seguem `[NV]` até execução/observação ao vivo no head do PR — baseline do gate já está em execução na janela principal. Nenhum commit, push, merge, deploy ou stage executado.

### Verificação local concluída — ciclo 125 (2026-11-25T08:20Z, append-only)

- `[EV]` Contrato DB executado com PG18 descartável em `:15435`: `db_ws_revoked_after_connect_rejected` 1 passed / 0 failed (08:17:49Z→08:17:51Z). `cargo fmt --all -- --check` RC 0; `cargo check -p flora-api` 0 erros; `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings` RC 0; `check_gate_integrity.py` PASS com 88 pisos (08:16:34Z→08:17:16Z). Required checks remotos seguem `[NV]` até o head do PR.

## Ciclo 126 — quota agregada transacional (2026-11-25T15:42Z, append-only)

- **Âncora**: `session_title` = `flora - quota agregada transacional`; branch `fix/126-aggregate-quota`; base `github/dev@cbf39dbb22c0`; critério 384/3125 — fecha residual P0 `ROADMAP.md:72`/`OBJETIVO.md:69`.
- **Entrega**: `create_with_quota` transacional com `pg_advisory_xact_lock`, `SUM(size_bytes)` ativo por org/workspace e `INSERT` na mesma transação; `upload_file`/`create_file` usam o mesmo caminho; contrato DB `db_aggregate_quota_rejects_second_upload` cobre 201 → 413, 1 linha e 0 blob órfão; piso `files` 7→8 em lockstep. Nenhuma migration, rota ou required check alterado.
- **Evidência local ([EV])**: contrato 1 passed e suíte `contract::files::db_` 8 passed em PG18 descartável em `:15436` (15:39:15Z→15:39:29Z); `cargo fmt --all -- --check` RC 0; `cargo check -p flora-core -p flora-api -p flora-tests` 0 erros; `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings` RC 0; `check_gate_integrity.py` PASS com 89 pisos (15:40:59Z→15:41:01Z); `git diff --check` RC 0. Roteiro/evidência em `.specify/validations/126-aggregate-quota/`.
- **[NV]**: required checks remotos no head do PR e efeitos de produção. Nenhum merge de `main`, deploy, auto-merge ou force-push executado por esta sessão.

## Estado verificado — 2026-11-23 (configuração de deploy)

- Contrato versionado: quatro workflows `workflow_dispatch` (staging ← `dev`, produção ← `main`) com branch guard, webhooks distintos, `cancel-in-progress: false` e fail-closed quando o segredo falta. Novos validadores determinísticos: `scripts/ci/check_deploy_workflows.py` (CI + self-test) e `scripts/deploy/check_endpoints.py` (self-test + verificação de web/API/CORS/bootstrap).
- Runbook `docs/governance/deploy-coolify-cloudflare.md` com matriz de FQDNs/tags/segredos, passos Coolify/Cloudflare, pendentes humanos e rollback; `README.md:61` aponta para ele.
- Gates locais: `check_deploy_workflows.py`, self-test, `check_gate_integrity.py` e self-test do checker de endpoints PASS. Medição ao vivo: produção `ok=true`; staging `ok=false` (web/FQDN ausentes e `/api/v1/bootstrap/status` → 404).
- **[NV]**: estado real das apps no Coolify, healthchecks, segredos a criar e DNS `flora-staging-web` — sem credenciais nesta estação. Nenhum deploy, merge, mudança de DNS ou credencial foi executado.

## Estado verificado — 2026-11-23 (configuração ao vivo)

- Healthchecks habilitados em `Flora`, `Flora - Staging` e `Flora Web` (GET, 10/5/5); app `Flora Web - Staging` criada no Coolify (Git `dev`, `/apps/frontend`, `/Dockerfile`, auto-deploy off) com `FLORA_API_BASE_URL` de staging.
- API de staging recebeu `FLORA_APP__ENV`, `FLORA_APP__BASE_URL`, `FLORA_APP__CORS_ORIGINS` e `FLORA_APP__JWT_SECRET` (valor não registrado). Três segredos de webhook criados no GitHub; DNS `flora-staging-web` criado no Cloudflare (CNAME proxied, confirmado por DoH).
- Deploys de staging (API e web) disparados; primeiro build da web falhou por caminho duplicado do Dockerfile, corrigido e redeploy disparado. Status final em `docs/governance/deploy-coolify-cloudflare.md` §8.
- **[NV]**: promoção `dev→main` da web de produção e remoção das env temporárias `FLORA_BOOTSTRAP__*` (prazo 2026-11-29) — decisões humanas, não executadas.

## Estado verificado — 2026-11-23T16:08Z (resultado final)

- Deploys de staging concluídos: API `finished`, web `finished`. `check_endpoints.py` → `ok=true` para produção e staging (7 sondas 200 em cada, CORS por origem correto).
- `bootstrap/status` em staging agora retorna 200, mas `available:false`: DB de staging contém dados; zero state do handoff segue pendente de reset humano.
- Nenhum deploy de produção, merge, force-push ou alteração de segredo de produção executado. Detalhes em `docs/governance/deploy-coolify-cloudflare.md` §8.

## Estado verificado — 2026-11-23 (ações Tier 4 autorizadas nesta sessão)

- Descoberto que o app de API de staging apontava para o **mesmo DB de produção** (`mdmv_core`); `DATABASE_URL` foi repontado para o database isolado `flora-staging-db` (`/flora_staging`), duplicata que apontava para produção removida. Redeploy da API de staging disparado.
- Removidas as quatro variáveis `FLORA_BOOTSTRAP__ADMIN_EMAIL`/`ADMIN_PASSWORD` da app da API de produção; redeploy disparado.
- App `Flora Web` promovida de `dev` para `main` e deploy disparado; deployment anterior `qmqbepulw7bjwysru6hy9svb` preservado para rollback.
- Rotacionados os dois `manual_webhook_secret_github` que haviam aparecido em saída de ferramenta; GitHub não possui hooks configurados (0), então não houve reconciliação externa.
- Resultado final das validações pendente da conclusão dos três builds.

## Estado verificado — 2026-11-25T18:37Z (fechamento 80/20 pós ciclo 126)

- **Promoção observada `[EV]`:** PR [#439](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/439) (base `main`, head `dev@75548f8dea`) passou a `merged: true` em REST e GraphQL às **18:19:18Z**; `github/main = a075a6ea8b`. Decisão humana — nenhum agente mesclou `main`, habilitou auto-merge, fez force-push ou disparou deploy.
- **Origem entregue `[EV]`:** PR [#438](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/438) (`1783000c7f`, quota agregada transacional) é ancestral de `github/dev = 75548f8dea`; a API REST segue `open`/`behind` com `merge_commit_sha` de ref temporário. Fechar/triagem é oportunidade de automação.
- **Gate `[EV]`:** `check_gate_integrity.py` PASS em worktree limpa de `github/dev` (89 pisos, 11 legs, `GATE_RC=0`); `check_deploy_workflows.py` + self-test PASS; 6/6 check-runs `success` no head exato; `e2e-browser` com 16 rotas `WCAG 2.2 AA: sem achados`.
- **Bloco 5:** nenhum candidato de `IMPLEMENTAÇÃO`/`CORREÇÃO` elegível. Os achados axe de 2026-11-22 (BC-01) foram fechados no ciclo 112 (`6288a85693`) e provados no CI; autoria no chat fechada no ciclo 116; DMs é placeholder P2 fora do Seed. Restam itens de autorização/capacidade e REFINIMENTO, listados em `.specify/queue/cycle-128-closure.md` e na nota corrente de `.specify/memory/STATE.md`.
- **Nenhum ciclo novo aberto:** encerramento na porta 0.9 com `backlog_de_fechamento` sem candidato elegível; zero código, PR, merge ou deploy por agente nesta sessão. Worktrees órfãs e arquivos sujos do checkout compartilhado preservados.
- **`[NV]`:** deploy/efeitos de produção e verificação ao vivo de proteção de branch. Registro didático completo: `.specify/queue/cycle-128-closure.md`; ledger `.specify/queue/concurrency.jsonl` linhas 163–164.

## Estado verificado — 2026-11-26T19:40Z (orquestração 80/20 v4.9, resumo append-only)

- **`[EV]`** ALVO `/home/luis/development/MDMV/projetos/flora`; FONTE_FACTORY ao vivo `18be3fb3` (prompt registrou `b1deab1`) — factory é fonte de ideias, nunca autoridade; nada transplantado.
- **`[EV]`** `gh api` nas proteções de `dev`/`main` → RC 0, contexts required `db-tests`, `dependency-review`, `frontend-build`, `rust-build`; `gh pr list --state open` → `[]`. Gate autoritativo `python3 scripts/ci/check_gate_integrity.py`: primeira execução RED por cache `cargo` corrompido (`cc-1.4.4` sem `src/target/`), restaurado do tarball oficial; reexecução **PASS** (11 legs / 89 pisos) em worktree limpa de `github/dev`; `check_deploy_workflows.py` PASS.
- **`[EV]`** Check-runs no head exato: required verdes/skip permitido; `mirror` e dois `build-and-push` falharam, advisory. `github/dev=b44b53cdea`, `github/main=a075a6ea8b`, `origin/dev=1910d1c7d5` (Forgejo divergente).
- **`[EV]`** `AGENTS.md` aprovado no working tree (`# Repository Guidelines`, oito seções), sem PR. Contagens SDD: 101 specs, 99 assessments, 8 bugs, 97 validations, 97 releases, constituição v1.4.0; cifras antigas permanecem como histórico.
- **`[EV]`** Bloco 5 sem candidato `IMPLEMENTAÇÃO`/`CORREÇÃO` elegível; restam autorização/capacidade/refinamento (BC-04/05/11, GAP-0.7, FORGE-01, CRED-01, RLS-01, TAU-01, ZIT-01, DM-01, SDD-01, DEP-01, PR-438, ISO-01, BC-06/07/08/09/10/13, HLT-01). Zero PR/commit/merge/deploy; 5 worktrees e checkout sujo preservados.
- **`[NV]`** CI futura, produção/deploy, credenciais, reconciliação Forgejo e decisões humanas: reconsultar ao vivo antes de agir.

- **Correção append-only (2026-11-26T19:50Z):** a referência ao INBOX de 26/11 na nota anterior é histórica/`[NV]`; o arquivo não existe neste checkout. O pacote de escalonamento ao SWE é `.specify/memory/STATE.md:1133-1145`.

## Estado verificado — 2026-11-29T12:14Z (drenagem de PRs e escalonamento, append-only)

- **`[EV]`** FONTE_FACTORY `18be3fb3`; `github/dev=e47eadefac`, `github/main=a075a6ea8b`; 1 worktree, 0 stashes; `git diff github/dev -- AGENTS.md` vazio. Gate 11 legs / 89; required checks verdes nos heads de #443/#444/#445; `mirror` advisory FAIL.
- **`[EV]`** PR #443 revalidado e escalonado (comentário 7255668110). PR #444 ACR `correct` (comentário 7255655806) e PR #445 ACR sem bloqueio de código (comentário 7255657410), ambos blocked por FORGE-01/Tier-4 e ausência de roteiro versionado. Nenhum merge/deploy/force-push por agente.
- **`[INF]`** Sem candidato elegível de implementação/correção; RLS, credenciais, DMs, E2E real e rastreabilidade SDD dependem de autorização/capacidade ou têm `fechamento=0`.
- **`[NV]`** credenciais Coolify, reconciliação Forgejo, produção e estado remoto após 12:14Z.

## Estado verificado — 2026-11-29T16:40Z (promoção humana e deploy, append-only)

- **`[EV]`** `git fetch github dev main`: `dev=dbf4d34b9b`, `main=e03820cefd`. PRs [#444](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/444), [#445](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/445) e [#443](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/443) MERGED por decisão humana às 13:55:15Z, 13:55:17Z e 14:13:55Z; zero PRs abertos; required checks verdes nos heads atuais; proteção intacta.
- **`[EV]`** Deploy automático em produção disparado pelo merge em `main`: API e Web `success` às 14:13:58Z/14:13:57Z. Efeitos reais e credenciais seguem **`[NV]`**.
- **`[EV]`** FONTE_FACTORY `89059bda`; contagens SDD inalteradas (111 assessments, 112 specs, 9 bugs, 108 validate/release); `feature.json` ancora `specs/110-mutation-pilot`; scripts SDD baratos ausentes por decisão registrada.
- **`[INF]`** Sem candidato elegível de implementação/correção; bloqueios restantes são autorização/capacidade/refinamento. Nenhum agente mesclou, deployou, force-pushou ou alterou proteção.

## Estado verificado — 2026-11-30 (ciclo 130: herança e consolidação, append-only)

- **`[EV]`** PR [#452](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/452) (`feature/129-rls-notifications`, RLS Fase 0c em `notifications`) mesclado em `dev` (`2d5c33b5fd`) sob CI verde (ADR-0003); worktree `.specify/queue/worktrees/rls-notifications-20261130` removida.
- **`[EV]`** Reconciliação `github/main` (`45c2ce0de8`) → `chore/130-inherit-and-consolidate` (`git merge --no-edit github/main`), integrando `chore/speckit-1.4.3-upgrade` (`aa7be315b8`, Spec Kit v1.4.3 + `--require-spec`/`FEATURE_DIR`).
- **`[EV]`** Fechamento de pendências herdadas: unificada `TenantTx` única por requisição em `flora-api/src/routes/notifications.rs` (ACR A2 do ciclo 129), preenchido `specs/128-rls-tenant-guards/spec.md` (ACR P3 do ciclo 128), atualizado `AGENTS.md` para 11 legs / 92 contratos (`tasks 7`), arquivado plano defasado `FLORA_AGENTS_MD_SYNTHESIS_PLAN.md` em `.specify/queue/consolidation-archive-20261127/` e descartado replay obsoleto `update/agents-md`.
- **`[EV]`** Gates locais em PostgreSQL 18 descartável (`:15441`) e workspace: `contract::notifications::db_` (`6/6`), `contract::tasks::db::db_` (`7/7`), `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny`, `cargo test --workspace` (`148/148`), `check_gate_integrity.py --remote` (`PASS`, 11 legs / 92 pisos), `check_deploy_workflows.py` + `--self-test` (`PASS`), e frontend (`check`/`lint`/`test:unit server`/`build`) todos exit 0.
- **`[NV]`** CI remoto do PR 130, limpeza final de branches órfãs pós-merge, promoção `dev → main`, tag `vX.Y.Z` e deploy em produção permanecem sob responsabilidade do fluxo de PR/SWE.

## Estado verificado — 2026-12-01 (ciclo 134; append-only)

- **`[EV]`** Ciclo 134 (`feature/134-rls-files`, base `feffadb9c3`, commit de código `e882ec6b6f`): seis handlers de arquivos na `TenantTx`; `FileRepository`/`FileService` com métodos `*_in_tx`; upload com staging fora da transação; contrato `files` 8/8; gate PASS 11 legs/92; prova RLS descartável com mutação e pós-commit EMPTY.
- **`[EV]`** `cargo test --workspace` 148 passed / 0 failed / 92 ignored; `cargo fmt`/`clippy`/`deny` RC 0; `git diff --check` RC 0.
- **`[NV]`** CI remoto do PR 134, ACR independente, merge em `dev`, atualização do PR #460 (`dev→main`), promoção e deploy.

### Estado verificado — 2026-12-01 (ciclo 135; append-only)

- Ciclo 135 (`135-password-generator`, `#462..#465`, SemVer `0.20.0 -> 0.21.0`, fecha `BF-PG-01`): gerador CSPRNG `xxxxxx-xxxxxx-xxxxxx-xxxxxx` (`passwordGenerator.ts`, `PasswordGeneratorField.svelte`) no Bootstrap e em `/settings` (`MemberManager.svelte`) + provisionamento local atômico em `POST /api/v1/roles/members` sob `TenantTx` com bloqueio `409` anti-takeover e `Debug` redacted.
- **[EV]** `contract::rbac::db::db_` `6/6`, `check_gate_integrity.py` `PASS (11 legs / 93 total)`, Vitest `server` `94/94`, `bun run test:e2e` `4 passed` + `18/18` WCAG 2.2 AA `sem achados`, 8 capturas Before/After `HTTP 200` em Gist público (`ea4a25bcf33d0f407cfa60143f7b7706`). **[NV]** CI remoto, ACR, merge e produção.

### Estado verificado — 2026-12-01 (ciclo 136; append-only)

- Ciclo 136 (`136-rls-rbac-hitl`, `#467..#469`, SemVer documental `0.21.0 -> 0.22.0`): migra todos os 9 handlers de `rbac.rs` e `require_hitl_operator` em `hitl.rs` para `TenantTx` única por requisição (`begin_tenant` + `finish_tenant_tx`), com Argon2id e `HitlReceiptAdapter::emit` fora da transação.
- **[EV]** `contract::rbac::db::db_` `6/6`, `contract::hitl::db::db_` `3/3`, `check_gate_integrity.py` `PASS (11 legs / 93 total)`, `cargo fmt`/`clippy`/`deny`/`test --workspace` RC 0, prova PG18 RLS + mutação (`roles`/`memberships`) PASS. **[NV]** CI remoto, ACR, merge e produção.

### Estado verificado — 2026-12-01 (ciclo 137; append-only)

- Ciclo 137 (`137-password-generator-qualification`, `#471..#472`, SemVer documental `0.22.0 -> 0.23.0`): qualificação completa `/speckit.assess.{intake,research,define,shape,decide}` (13 jurisdições, 13 concorrentes, `ADOPT/ADAPT/DEFER/AVOID/REJECT`) + hardening UX/WCAG/anti-lockout no Bootstrap, `PasswordGeneratorField.svelte` e `i18n`.
- **[EV]** `check`/`lint`/`test:unit`/`build` PASS e `bun run test:e2e` **4 passed (50.1s)** + `18/18` WCAG 2.2 AA `sem achados`. **[NV]** CI remoto, ACR, merge e produção.

### Estado verificado — 2026-12-01 (ciclo 138 — fechamento Fase 0 RLS; append-only)

- Ciclo 138 (`138-rls-ws-org`, `#474..#475`, SemVer documental `0.23.0 -> 0.24.0`): migra `org.rs`, `websocket.rs` e `auth.rs::select_organization` para `TenantTx`, encerrando 100% da Fase 0 do `RLS-01`.
- **[EV]** `contract::websocket::db_` `9/9`, `contract::auth::db_` `25/25`, `check_gate_integrity.py` `PASS (11 legs / 93 total)`, `check_deploy_workflows.py --self-test` `PASS`, `cargo fmt`/`clippy`/`deny`/`test --workspace` RC 0 e prova PG18 nas 9 tabelas tenant diretas + `organizations` PASS. **[NV]** CI remoto, ACR, merge e produção.

## Estado verificado — 2026-12-01 (ciclo 139; append-only)

- `[EV]` Ciclo 139 (`139-collaborative-workspace-tasks`) fecha `BF-TASK-01`: `GET /api/v1/tasks?workspace_id=` lista todas as tarefas ativas do workspace (com `assignee_name`, filtro `assignee_id` opcional); `/tasks` ganha seletor de status sem arraste (WCAG 2.2 SC 2.5.7), responsável, filtro e exclusão confirmada.
- `[EV]` Local: contratos `tasks 8/8`, `notifications 6/6`, `check_gate_integrity.py` 11 legs / 94 total, Vitest server 100 testes, Playwright Chromium 4 passed com 0 achados WCAG 2.2 AA. Evidência: `.specify/validations/139-collaborative-workspace-tasks/evidence.md`.
- `[EV]` Contagens por `find`: assessments=117, specs=124, validations=134, releases=120.
- `[NV]` CI remoto no head do PR, ACR independente e promoção `dev -> main`.
- Release proposta `0.24.0 -> 0.25.0` (documental; bump/tag ficam com o SWE).

## Fechamento do ciclo 140 — 2026-12-01T16:30Z (append-only)

**session_title:** `flora - endurecimento do quadro de tarefas (140)` · **session_id:** `orch-20261201T1448Z-140-task-board-hardening`.

- **[EV]** PR [#488](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/488) (`feature/140-task-board-hardening`, head `fdb94de913`) MERGED em `dev` em `13af3f8495` (2026-12-01T16:02:32Z) com os quatro required contexts SUCCESS no head exato (`frontend-build` 46684610774, `rust-build`/`db-tests` 46684611528, `dependency-review` 46684690716) e advisories `e2e-browser`/`supply-chain-vet` verdes; issues #485–#487 fechadas.
- **[EV]** Gates locais no branch final: `fmt`/`clippy`/`deny` RC 0; `cargo test --workspace` 148 passed / 95 ignored; contrato `contract::tasks::db::db_` 9 passed; `check_gate_integrity.py` PASS (11 legs / 95); `check_deploy_workflows.py` + `--self-test` PASS; frontend `check` 0/0, `lint` limpo, Vitest server 24 arquivos / 106 testes, `build` ok; E2E 4 passed (2.9m) com 20 pontos WCAG 2.2 AA sem achados.
- **[EV]** ACR independente em duas rodadas (`ACR140TaskBoard`, `ACR140Round2`): `Verdict: correct` sem blockers; três achados da rodada 1 corrigidos e confirmados na rodada 2.
- **[EV]** Reconciliação de topologia PR [#489](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/489) (merge-only, árvore idêntica a `dev`) MERGED em `e9d0e6c67b`; `main` (`176cf4a313`) passou a ser ancestral de `dev`.
- **[EV]** Promoção PR [#490](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/490) (`dev -> main`) aberta e escalada ao SWE com pacote completo; nenhum agente mesclou `main`, deployou, force-pushou ou alterou proteções.
- **[NV]** Merge de #490 em `main`, deploy automático de produção, efeitos pós-deploy e tag `0.25.1`.
- Release documental `0.25.0 -> 0.25.1`; itens fechados: `BF-TASK-02` (achados ACR 139). Backlog remanescente: 403-vs-404 cross-org (produto), rate limiting por IP/proxy (topologia), advisories do ACR 140.

## Fechamento do ciclo 141 — 2026-12-01T23:26Z (append-only)

**session_title:** `flora - gestão de mensagens do próprio autor e autoria escopada à organização (141)` · **session_id:** `orch-20261201T1725Z-141-chat-ownership`.

- **[EV]** PR [#495](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/495) (`feature/141-chat-ownership`, head `25f70c22`) MERGED em `dev` em `fb1e7e469f` com os quatro required contexts SUCCESS no head exato (`frontend-build` 46768526921, `rust-build`/`db-tests` 46768526656, `dependency-review` 46768526656) e advisories `e2e-browser`/`supply-chain-vet` verdes; issues #492–#494 fechadas.
- **[EV]** Gates locais no branch final: `fmt`/`clippy -D warnings`/`deny` RC 0; `cargo test -p flora-core -p flora-api -p flora-tests` 93 passed / 96 ignored; contrato `contract::messaging::db_` 6 passed; `check_gate_integrity.py` PASS (11 legs / 96); `check_deploy_workflows.py` + `--self-test` PASS; frontend `check` 0/0, `lint` limpo, Vitest server 25 arquivos / 111 testes, `build` ok; sonda focada em navegador real 8/8 com capturas (`03b-chat-edited.png`, `03c-chat-deleted.png`) e `WCAG 2.2 AA em /channels: sem achados`.
- **[EV]** ACR independente em duas rodadas (`ACR141ChatOwnership`, `ACR141Round2`): `Verdict: correct` sem blockers; as duas lacunas de requisito (região viva de sucesso, selo em respostas de thread) e cinco advisories foram corrigidos e reconfirmados.
- **[EV]** PR [#490](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/490) (`dev -> main`, ciclo 140) foi mesclado pelo SWE em `d104310b44` durante este ciclo; a reconciliação de topologia foi aberta como PR [#496](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/496) (dev era ancestral de main; o merge devolve `main` como ancestral de `dev` e leva esta nota).
- **[NV]** Promoção `dev -> main` do ciclo 141, deploy automático de produção, efeitos pós-deploy e tag `0.25.2`.
- Release documental `0.25.1 -> 0.25.2`; itens fechados: `BF-CHAT-01` (paridade de edição/exclusão no chat) e `BF-CHAT-02` (autoria escopada à organização). Backlog remanescente: rate limiting por IP/proxy (topologia), 403-vs-404 cross-org (produto), advisories do ACR 141.

## Estado verificado — 2026-12-10F (ciclo 200: drift README/AGENTS; append-only)

- **`[EV]`** Abertura do ciclo de fechamento operacional do Seed v0.1 (prompt de orquestração v5.1): drenagem do PR #772 `dev→main` (head `492bed37e`) com required checks SUCCESS ao vivo ⇒ fila do SWE, intocado; worktrees `impl/*` preservadas por decisão registrada (conteúdo mergeado via ciclos 191/195/190).
- **`[EV]`** Sondas de produção em 2026-12-10: `check_endpoints.py` `ok=true` (7 probes 200; 1ª sondagem com web=0 transitório, reexecução + curl = 200). `cargo test --workspace` na sessão anterior: 208 passed/0 failed/169 ignored; Vitest server 153/153; contracts DB `tasks` 13/13, `dms` 24/24, `notes` 3/3 em PG18 fresco.
- **`[EV]`** Drift documental fechado no ciclo: README sem contagens hardcoded (o defeito recorreu: ciclo 192 gravou "14/145", ciclo 197 elevou pisos a 15/156) + `AGENTS.md` verificada contra fontes executáveis; `check_gate_integrity.py` PASS (15/156) na worktree do ciclo.
- **`[NV]`** CI remoto/ACR do PR do ciclo 200, merge em `dev` (tríade), atualização de #772 e ações Tier 4: merge de #772 pelo SWE, tag `v0.39.0` + SBOM, passo 2 do ADR-0006 (`flora_app` + `SECURITY DEFINER`), remoção das envs `FLORA_BOOTSTRAP__*` em produção, validação com IdP real e carga 2 vCPU/4 GB. Nenhuma ação `main`/deploy/tag executada por agente.

## Estado verificado — 2026-12-10G (ciclo 201: round-trip HITL D15; append-only)

- **`[EV]`** Abertura: PR #772 `dev→main` MERGED pelo SWE entre os ciclos (`github/main@8386f02b4`); zero PRs abertos; `scripts/deploy/check_endpoints.py` `ok=true` pós-merge (7 probes 200).
- **`[EV]`** Bug D15 fechado por execução: `scripts/contract/check_hitl_receipt_roundtrip.py` contra os validadores atuais da Autonoma (import somente-leitura) → **11/11 PASS** (verify+ingest do envelope Flora; rejects Tier 4 exatos; canonical/HMAC cruzados com o vetor Rust); `--self-test` PASS; `cargo test -p flora-api hitl_receipt` 3 passed. Nenhum drift Flora→Autonoma; nenhum código de runtime alterado.
- **`[EV]`** Divergência RT-004b: ingest atual da Autonoma normaliza `next_stage` com `.lower()` e aceita caixa alta (plano de 2026-11-21 esperava rejeição); emissor Flora já rejeita caixa alta — caminho bilateral íntegro. Registrada no bug + INBOX da Autonoma (`INBOX-flora-hitl-rt004b-next-stage-case-2026-12-10.md`).
- **`[EV]`** `check_gate_integrity.py` PASS na worktree (15 legs/156 intactos).
- **`[NV]`** CI remoto + ACR do PR do ciclo 201; wiring do harness no CI (runner sem árvore irmã da Autonoma — oportunidade registrada); reconciliação `main→dev` + próxima promoção são do fluxo §7 pós-merge.

## Estado verificado — 2026-12-10H (ciclo 202: auditoria holdout WS8 + fixes; append-only)

- **`[EV]`** Equivalência impl×dev por diff de arquivos: conteúdo de `impl/flora-holdout@219d1e737` já estava na `dev` via PR #747 (ciclo 190) — arquivos holdout idênticos, exceto `support.rs` (+1 linha adaptada) e `oidc_mock.rs` (evoluído no ciclo 166). Branch preservada intocada (duplicata histórica; razão atualizada no ledger).
- **`[EV]`** Suíte holdout reexecutada no head `bb6aa8424`: baseline **7 passed/5 FAILED** (login 503 discovery, callback issuer morto, logout coluna `id_token`, refresh pós-remoção 200, RS512 aceito). Pós-fix: plain **6/6**, ignorada PG18 **9/9**, leg auth **29/29** (nova regressão `db_refresh_after_membership_removal_rejected`, piso auth 28→29 lockstep = 157 total), unitários oidc 14 passed, fmt/clippy/oráculo PASS.
- **`[EV]`** Fixes: refresh recheca membership (401 `SessionExpired`); verifier exige header alg == alg declarado no JWK. Adaptações de teste ao contrato entregue no ciclo 166 (mock discovery, `id_token_hint`, `end_session_url`, path via discovery).
- **`[NV]`** CI remoto + ACR do PR do ciclo 202; reconciliação/promoção §7 pós-merge; suíte holdout DB segue manual por desenho (3 testes puros recém-designorados rodam no gate normal).

## Estado verificado — 2026-12-11 (ciclo 203: export de workspace spec 190; append-only)

- **`[EV]`** Abertura: PR #780 `dev→main` MERGED pelo SWE (`main=c02b76645`); zero PRs abertos; tags v* = 0. Implementação P1 (export) vencedora do diagnóstico Anexo F (192/3125) sobre carga (108) e OTLP (24).
- **`[EV]`** `GET /api/v1/workspaces/{id}/export` entregue: membership-gated (precedente `export_tasks`), uma `TenantTx`, JSON completo (workspace/membros/tasks/notas/canais+mensagens/arquivos-metadados) com loops de completude; bytes e DMs excluídos por desenho.
- **`[EV]`** Contratos DB do leg `workspace` **5/5** em PG18 fresco (2 novos: conteúdo completo p/ membro; 422 cross-org + 403 não-membro); fmt/clippy PASS; oráculo PASS com piso novo (**159** total, workspace 3→5 lockstep nos três lugares).
- **`[NV]`** CI remoto + ACR do PR do ciclo 203; reconciliação/promoção §7 pós-merge; UI de export fora da v1 (follow-up P1).

## Estado verificado — 2026-12-11J (ciclo 204: botão Exportar workspace na UI; append-only)

- **`[EV]`** Abertura: PR #783 `dev→main` OPEN aguardando o SWE (required verdes verificados no ciclo 203); tags v* = 0; drenagem = fila do SWE intocada.
- **`[EV]`** UI entregue: botão "Exportar workspace" em `/tasks` (downloadBlob + anchor `flora-workspace-<id>-export.json`, espelho de `exportTasks`), i18n pt-BR (`tasks.exportWorkspace`, `tasks.workspaceExported`, `error.exportWorkspace`).
- **`[EV]`** Gates frontend locais: `bun run check` 0/0, `lint` exit 0, Vitest `server` 153/153, `build` exit 0. E2E headless local **2 passed** (setup + `workspace-export.e2e.ts`): download real com filename/JSON conferidos e captura salva — a 1ª rodada falhou só na asserção do workspace presumido (página prefere `9999…`); teste derivado do filename real. Duas tentativas iniciais travaram no wrapper de fila do cargo local (lock durante `cargo run` do webServer × minter); contorno de venue: pré-build + servidores diretos reusados — ambiente local, não produto.
- **`[NV]`** CI remoto (frontend-build required roda o arquivo novo só no advisory `e2e-browser`) + ACR do PR; reconciliação/promoção §7 pós-merge.

## Estado verificado — 2026-12-11K (ciclo 205: correção da suíte client de login; append-only)

- **`[EV]`** Abertura: PR #783 `dev→main` MERGED pelo SWE (`main=bef79aa5f`, 2026-12-11T10:09:57Z); zero PRs abertos; tags v* = 0.
- **`[EV]`** Sonda do projeto `client` (advisory, nunca executado nos ciclos recentes): **9 failed / 6 passed (15)** no checkout compartilhado — 5× strict-mode (`'Entrar'` também casa `'Entrar com SSO'`), 4× botão de primeira configuração nunca aparece. Causa-raiz: o redesenho da página renderiza o setup direto quando `canBootstrap` e deixou o botão num ramo `{:else}` guardado pelo próprio `canBootstrap` (inalcançável); testes seguiam o fluxo antigo de clique.
- **`[EV]`** Pós-fix na worktree do ciclo: `client` **15/15 passed**, `server` 153/153, `svelte-check` 0/0, lint limpo. Bloco morto removido da página + chaves i18n órfãs (`auth.login.newInstall`, `auth.login.firstSetup`) removidas (0 referências restantes).
- **`[NV]`** CI remoto + ACR do PR do ciclo 205. Recomendação registrada (decisão SWE, não executada): promover o projeto `client` ao job required `frontend-build` — foi exatamente a ausência de gate que deixou a suíte apodrecer.

## Estado verificado — 2026-12-11L (ciclo 206: suíte client promovida ao gate required; append-only)

- **`[EV]`** Abertura: PR #783 `dev→main` MERGED pelo SWE (`main=bef79aa5f`, 2026-12-11T10:09:57Z); comentário de escalação do ciclo 205 repostado com sucesso após janela de HTTP 504 do GitHub; tags v* = 0.
- **`[EV]`** Diagnóstico Anexo F: `GATE-206a` (GOVERNANÇA por falso-verde demonstrável, 432/3125) — a suíte client estava vermelha (9/15) com o required `frontend-build` verde, porque só o projeto `server` roda no job.
- **`[EV]`** Mudança mínima em `.github/workflows/ci.yml` (+7 linhas): steps "Install Chromium (browser tests)" (`bunx playwright install --with-deps chromium`, padrão do job `e2e-browser`) e "Unit tests (client, headless Chromium)" dentro do job required existente, gate-proof preservado como último step; nenhum contexto renomeado.
- **`[EV]`** Local na worktree: projeto client **15/15 passed**; `check_ci_path_policy.py`, `check_ci_canaries.py` (+`--self-test`), `check_gate_integrity.py` (159 total) e `check_deploy_workflows.py` todos PASS com o diff aplicado.
- **`[NV]`** Primeira execução do browser mode em runner CI (install do Chromium + suíte no `frontend-build`) — provada pelo CI do PR; flakiness de primeira exposição é o risco aceito e reversível por revert.

## Estado verificado — 2026-12-11M (ciclo 207: cache de browsers do Playwright; append-only)

- **`[EV]`** Abertura: PR #783 `dev→main` MERGED pelo SWE (`main=bef79aa5f`, 2026-12-11T10:09:57Z — registrado na abertura do ciclo 206 como `f888151e1`/`bef79aa5f` conforme a cadeia de merges da promoção); zerado de PRs abertos; tags v* = 0.
- **`[EV]`** Diagnóstico Anexo F: `CACHE-207a` (192/3125) executa o advisory registrado na ACR do ciclo 206 — cache de `~/.cache/ms-playwright` com chave única por lockfiles nos jobs `frontend-build` (ci.yml) e `e2e-browser` (rust.yml); steps de install permanecem e são idempotentes.
- **`[EV]`** Local: guards de CI todos PASS com o diff (`check_ci_path_policy.py`, `check_ci_canaries.py` + self-test, `check_gate_integrity.py` 159, `check_deploy_workflows.py`); YAML dos dois workflows válido; diff = 2 arquivos, +19 linhas.
- **`[NV]`** Cache hit/save observáveis só nas runs remotas (PR popula; runs seguintes colhem) — registrado assim no evidence.md, sem prometer economia não medida.

## Estado verificado — 2026-12-11N (ciclo 208: triagem dos INBOX abertos; append-only)

- **`[EV]`** Abertura: PR #790 `dev→main` MERGED pelo SWE (`main=05b8a18f9`); PR #793 OPEN aguardando SWE (required verdes verificados no ciclo 207) — fila intocada; tags v* = 0.
- **`[EV]`** Sondas read-only: `check_endpoints.py` produção **e** staging `ok=true` (7/7 probes 200, 2026-12-11); mirror Forgejo sincronizado (`ls-remote origin` == GitHub em `dev`/`main`).
- **`[EV]`** `legacy-scan` pinado reexecutado: baseline **1 finding** (`dark-mode-toggle`, `app.html:33`) → fix de sincronização do `<meta name="color-scheme">` (script inicial + `theme.ts`) → **0 findings** (155 arquivos); check 0/0, lint limpo, server 153/153, client 15/15, build ok.
- **`[EV]`** Triagem completa: INBOX locais (MWG resolvido; repaginação executada exceto agregador Tier 4; correções interagentes resolvidas D15/D11/ADR-0008) com disposições anexadas; 13 INBOX `flora-*` da Autonoma classificados (7 encerrados por evidência/superação, RT-004b e Tier 4s reafirmados ao dono, `must_change_password` como candidato com assess próprio) e delegação consolidada escrita em `MDMV-Autonoma/.specify/memory/INBOX-flora-triagem-208-2026-12-11.md`.
- **`[NV]`** CI remoto + ACR do PR do ciclo 208; decisões SE dos itens delegados (agregador, ponte terceiro repo, separação de funções SWE, roteamento de harnesses, RLS runtime, confirmações operacionais Coolify).

## Estado verificado — 2026-12-11O (ciclo 209: delta de INBOX + must_change_password spec 191; append-only)

- **`[EV]`** Abertura: PR #793 `dev→main` MERGED pelo SWE (2026-12-11T13:09:40Z); zero PRs abertos; tags v* = 0. Delta de INBOX desde a triagem do ciclo 208: único item novo = `INBOX-soberania-cloudflare-config-2026-12-11.md` (Autonoma) — sintoma reverificado independente (www 308→apex, apex `/calculadora/` 404); dono correto Autonoma/SWE (credencial Cloudflare = Tier 4); recibo escrito no INBOX do repo Soberania Digital e adendo na delegação 208. Nenhuma configuração/deploy executado por agente.
- **`[EV]`** Spec 191 entregue (backend v1): migration `20261211000001` (default false), flag nascido só no provisionamento por admin, sinal no `password/login`, `POST /auth/change-password` (401 atual errada / 422 nova fraca / troca limpa o flag). Leg auth **30/30** em PG18 fresco (contrato novo do ciclo completo) + rbac **7/7**; clippy/fmt PASS; oráculo PASS com piso novo (**160** total, auth 29→30 lockstep). Incidente de implementação registrado no evidence.md (bind fora de ordem nos INSERTs, corrigido).
- **`[NV]`** CI remoto + ACR do PR do ciclo 209; UI de troca forçada (follow-up), revogação de sessões antigas pós-troca (limitação v1), decisões SE delegadas (agregador, ponte, separação SWE, harnesses, RLS runtime).

## Estado verificado — 2026-12-11P (ciclo 210: UI de troca forçada de senha, spec 192; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #797 MERGED pelo SWE (2026-12-11T14:23:52Z, `main=eed74650a`); prod `check_endpoints.py ok=true` 7/7 em retry (1ª tentativa teve timeout web transitório); staging com hosts presumidos → API não resolveu (`[NV]`, não afirmado fora do ar). `visual/154-157` (1 commit só de PNGs em docs/visual, sem worktree) classificada preservada desconhecida e intocada; `impl/*` preservadas intocadas.
- **`[EV]`** Spec 192 entregue (só frontend): `AuthState.hasPendingPasswordChange` persistido; login sinalizado → `/change-password`; página `(auth)/change-password` com validações cliente (policy/mismatch/igual-à-atual) e submit via fetch direto (401 = atual errada, sem `lockSession`); guard no `(app)` desvia com flag ligado. Suítes: server **153/153**, client **24/24** (+9 casos); svelte-check 0/0; lint PASS; build OK; captura real headless `CAPTURE PASS` (fluxo completo até `/select-org`, relogin limpo, senha inicial 401) com PNGs conferidos.
- **`[NV]`** CI remoto + ACR do PR do ciclo 210; axe dedicado na rota nova; Safari/iOS; troca voluntária em settings (follow-up) e revogação de sessões pré-troca (follow-up backend); decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses).

## Estado verificado — 2026-12-11Q (ciclo 211: revogação de sessões na troca de senha, spec 193; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #800 MERGED pelo SWE (2026-12-11T15:54:52Z, `main=0192fbae4`); INBOX da Autonoma sem item novo desde o ciclo 210; `impl/*` + `visual/154-157` preservadas intocadas. Prod `check_endpoints.py ok=true` 7/7 em retry (web_root 0 transitório na 1ª sonda do dia).
- **`[EV]`** Spec 193 entregue (backend): `POST /auth/change-password` agora revoga todas as sessões do usuário exceto a rotacionadora antes de gravar o novo hash, e a gravação virou CAS sobre o hash verificado (`replace_password_hash` com predicado) — fecha a limitação v1 da spec 191 e o advisory verify→replace da ACR #795. Leg auth **31/31** em PG18 fresco (contrato novo: alheia 401 no refresh, atual 200, exatamente 1 sessão ativa; CAS velho recusado sem gravar); `cargo test --workspace` exit 0; clippy/fmt PASS; oráculo PASS (**161**, auth 30→31 lockstep).
- **`[NV]`** CI remoto + ACR do PR do ciclo 211; corrida concorrente real sob revogação (mitigação documentada, prova determinística só no repositório); WebSocket sob revogação; troca voluntária em settings (follow-up); decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas).

## Estado verificado — 2026-12-11R (ciclo 212: troca voluntária de senha em settings, spec 194; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #803 MERGED pelo SWE (2026-12-11T16:52:49Z, `main=4d138068f`); prod `check_endpoints.py ok=true` 7/7 na 1ª sonda; INBOX da Autonoma sem item novo; `impl/*` + `visual/154-157` preservadas intocadas.
- **`[EV]`** Spec 194 entregue (só frontend): form da troca forçada extraído para `PasswordChangeForm` compartilhado (página da spec 192 intacta na suíte); `AuthState.authMethod` persistido (`password`/`oidc`/`null` legado); seção "Senha" em settings só para sessões por senha, com confirmação `role="status"` sem navegar e aviso de encerramento das demais sessões. Suítes: server **153/153**, client **29/29** (+5 casos); check/lint PASS; build OK; captura real headless `CAPTURE PASS` com PNGs conferidos (seção visível, campos limpos, confirmação verde).
- **`[NV]`** CI remoto + ACR do PR do ciclo 212; sessões pré-194 sem a seção até novo login (default seguro); axe dedicado; Safari/iOS; decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas).

## Estado verificado — 2026-12-11S (ciclo 213: 401 de sessão expirada no form de senha, spec 195; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #806 MERGED pelo SWE (2026-12-11T17:43:44Z, `main=93b33f926`); prod `check_endpoints.py ok=true` 7/7 em retry (web_root 0 transitório na 1ª sonda); INBOX sem delta; preservadas intocadas.
- **`[EV]`** Spec 195 entregue (só frontend, fluxo de bug): `PasswordChangeForm` discrimina os dois 401s — handler JSON `invalid_credentials` segue "Senha atual incorreta." (preserved, teste intacto); qualquer outro 401 (rejeição texto puro do extractor) ⇒ logout local + `/login?error=session_expired` com mensagem própria "Sua sessão expirou. Entre novamente.". Suítes: server **153/153**, client **32/32** (+3 casos); check/lint/build PASS; oráculo PASS (161). Fecha o advisory repetido nas ACRs #798/#801/#804.
- **`[NV]`** CI remoto + ACR do PR do ciclo 213; formato futuro do corpo do extractor (ramo robusto por construção); Safari/iOS; decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas).

## Estado verificado — 2026-12-11T (ciclo 214: axe nas rotas de senha, spec 196; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #809 MERGED pelo SWE (2026-12-11T18:28:23Z, `main=a981a3160`); prod `check_endpoints.py ok=true` 7/7 na 1ª sonda; INBOX sem delta; `impl/*` + `visual/154-157` preservadas intocadas.
- **`[EV]`** Spec 196 entregue (só teste): spec e2e novo `password-routes-a11y.e2e.ts` leva `/change-password` (flag arranjado no storage mintado) e a seção "Senha" de `/settings` (escopo via include do axe) ao gate WCAG 2.2 AA existente — execução local **3 passed** com zero violações nas duas superfícies (anotações `wcag-axe` limpas); nenhuma mudança de produto necessária. Fecha o `[NV]` de a11y herdado dos ciclos 210/212/213. Unit reexecutadas: server **153**, client **32**; check/lint PASS; oráculo PASS (161).
- **`[NV]`** Resultado remoto do job advisory `e2e-browser` no PR do ciclo 214 + ACR; login público e dark mode das rotas de senha fora do escopo; decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas).

## Estado verificado — 2026-12-11U (ciclo 215: eventos de auditoria de autenticação, spec 197; append-only)

- **`[EV]`** Abertura: #812 OPEN drenado como fila intocada do SWE (required verdes no head; o `e2e-browser` cancelado por timeout de 35m sem step falho já foi corrigido factualmente no PR — medianas recentes ~11m success, 1 outlier isolado, sem tuning de timeout justificado); zero PRs para `dev/`; prod `ok=true` 7/7 em retry (web 0 transitório na 1ª sonda); INBOX sem delta; `impl/*` + `visual/154-157` preservadas intocadas.
- **`[EV]`** Spec 197 entregue (backend): eventos estruturados `audit password_login_succeeded`/`password_login_failed` (motivo interno sem mudar o 401 uniforme)/`password_change_completed` (revoked_sessions + was_forced) + campo aditivo `revoked_sessions` na resposta da troca. Leg auth **31/31** em PG18 fresco (assert novo no contrato da spec 193; anti-oracle intacto); `cargo test --workspace` exit 0; clippy/fmt PASS; oráculo PASS (**161**, piso intacto).
- **`[NV]`** CI remoto + ACR do PR do ciclo 215; captura dos eventos em runtime com subscriber real (prova por inspeção + campo contratual); persistência/OTLP e exibição da contagem na UI (follow-ups); decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas).

## Estado verificado — 2026-12-11V (ciclo 216: importação de tarefas em JSON, spec 198; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção combinada #812 MERGED pelo SWE (2026-12-11T20:50:12Z, `main=6706a300b` — ciclos 214+215 em produção); prod `check_endpoints.py ok=true` 7/7 em retry (web 0 transitório na 1ª sonda); INBOX sem delta; `impl/*` + `visual/154-157` preservadas intocadas.
- **`[EV]`** Spec 198 entregue (backend): `POST /api/v1/tasks/import/json` com a mesma semântica do import CSV (guardas org/membro/workspace/TASK_WRITE, validação por item extraída p/ `validate_import_row` compartilhado, resumo `{imported, skipped, errors}` na mesma `TenantTx`, teto de 10MiB). A pesquisa de campo corrigiu a premissa inicial: o import CSV já existia completo — o ciclo adiciona a entrada JSON sobre o núcleo provado. Leg tasks **14/14** em PG18 fresco (contrato novo + CSV intacto sem tocar asserções); workspace test exit 0; clippy/fmt PASS; oráculo PASS (**162**, tasks 13→14 lockstep).
- **`[NV]`** CI remoto + ACR do PR do ciclo 216; UI de import em JSON (follow-up); `assignee_id` no payload (paridade atual com CSV); decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas).

## Estado verificado — 2026-12-11W (ciclo 217: UI de importação de tarefas em JSON, spec 199; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #816 MERGED pelo SWE (2026-12-11T21:57:24Z, `main=ef22bc399` — ciclo 216 em produção); prod `check_endpoints.py ok=true` 7/7 na 1ª sonda; INBOX sem delta; `impl/*` + `visual/154-157` preservadas intocadas.
- **`[EV]`** Spec 199 entregue (só frontend): página de tarefas ganha "Importar JSON" (mesmas condições do CSV), parse client-side tolerante (array puro ou envelope, inválido ⇒ erro pt-BR sem rede), envio ao endpoint da spec 198 e resumo/erros idênticos ao fluxo CSV com reload do board. E2E novo **2 passed** local com screenshot conferido (resumo `1 importada(s), 1 ignorada(s)`, `L2: title is required`, card criado em Em andamento); unit 153/32; check/lint/build PASS.
- **`[NV]`** CI remoto + ACR do PR do ciclo 217 (job advisory `e2e-browser` executa o spec novo); arquivo >10MiB pela UI; Safari/iOS; decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas).

## Estado verificado — 2026-12-11X (ciclo 218: screenshots antes/depois obrigatórios em PRs de UI, spec 200; append-only)

- **`[EV]`** Instrução do operador: screenshots demonstrando as alterações (antes/depois) são **obrigatórios** em PRs que alterem UI/UX/design/engenharia de interface. Auditoria: os PNGs dos ciclos 210/212/217 existiam só em `/tmp/opencode/<ciclo>-shots/` — fora do repo e fora dos PRs (lacuna explicitamente sinalizada pelo operador).
- **`[EV]`** Spec 200 entregue (evidência/convenção): pares antes/depois versionados em `.specify/validations/{210,212,213,217}-*/captures/` (10 PNGs conferidos visualmente; "antes" novos capturados do app real — login, settings sem seção e header no build pré-217 `9f2b96e81` com auto-seleção real de org), regra permanente registrada no `AGENTS.md` (Frontend) e PR do ciclo com imagens embutidas. Comentários nos PRs #795/#804/#807/#817 após o merge.
- **`[NV]`** Renderização dos links no GitHub (verificação pós-criação do PR) + CI/ACR do ciclo 218; pendências Tier 4 herdadas inalteradas.

## Estado verificado — 2026-12-12Y (ciclo 219: URLs raw nos embeds de screenshot, spec 201; append-only)

- **`[EV]`** Incidente 404 no #819 diagnosticado por `curl -sI`: URL `blob/<branch>/…` responde `200 text/html` (quebra como `<img>`); `raw.githubusercontent.com/<branch>/…` responde `200 image/png`. Correção ao vivo aplicada e verificada por releitura: 2 embeds no #819, 10 no #820 e comentários dos #795/#804/#807/#817 migrados para raw.
- **`[EV]`** Spec 201 entregue (só convenção): bullet do `AGENTS.md` emendado para prescrever URLs absolutas raw e proibir o formato blob, com a razão registrada. Nenhum código de produto.
- **`[NV]`** CI + ACR do PR do ciclo 219; conferência visual final na UI web do GitHub pelo operador/SWE.

## Estado verificado — 2026-12-12Z (ciclo 220: axe do login público e do dark mode, spec 202; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção combinada #819 MERGED pelo SWE (2026-12-12T00:44:19Z, `main=8c155dd39` — ciclos 217+218+219 em produção); prod `check_endpoints.py ok=true` 7/7 em retry (web_root 0 transitório na 1ª sonda pós-merge); INBOX sem delta; `impl/*` + `visual/154-157` preservadas intocadas.
- **`[EV]`** Spec 202 entregue (só teste): `password-routes-a11y.e2e.ts` ganha auditoria do `/login` público (contexto sem storageState) e das variantes dark da página forçada e da seção Senha (`enableDarkMode` do seed-flow) — execução local **6 passed** com zero violações nas 5 auditorias WCAG 2.2 AA; nenhuma mudança de produto necessária. Fecha os `[NV]` de cobertura dos ciclos 214/218. Unit reexecutadas: 153/32; check/lint PASS.
- **`[NV]`** CI remoto (job advisory `e2e-browser`) + ACR do PR do ciclo 220; login com `?error=` (mensagem coberta pela suíte client do 213); Safari/iOS; decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas).

## Estado verificado — 2026-12-12AA (ciclo 221: aviso de sessões encerradas na troca de senha, spec 203; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção combinada #819 MERGED pelo SWE (2026-12-12T00:44:19Z, `main=8c155dd39` — ciclos 217+218+219 em produção); prod `check_endpoints.py ok=true` 7/7 na 1ª sonda; delta de INBOX = item tirateima (flake Svelte/Forgejo + logs/rerun) classificado dono correto tirateima+SWE Tier 4, adendo na triagem da Autonoma, nenhuma execução; `impl/*` + `visual/154-157` preservadas intocadas.
- **`[EV]`** Spec 203 entregue (só frontend): `PasswordChangeForm` repassa `revoked_sessions` (parse defensivo, ausente⇒0) ao `onsuccess`; settings exibe "N outra(s) sessão(ões) foi(ram) encerrada(s) para sua segurança." quando >0 e a mensagem simples anterior nos demais casos; página forçada intacta. Unit client **33/33** + server **153**; e2e novo de duas sessões **2 passed** com screenshot antes/depois versionado em `captures/`.
- **`[NV]`** CI remoto + ACR do PR do ciclo 221; renderização final dos embeds raw na UI web; Safari/iOS; decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas).

## Estado verificado — 2026-12-12AB (ciclo 222: assignee_id no import de tarefas, spec 204; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #827 MERGED pelo SWE (2026-12-12T03:17:20Z, `main=f1bb7e3b7` — ciclo 221 em produção); prod `check_endpoints.py ok=true` 7/7 em retry (web_root 0 transitório pós-merge); delta de INBOX (runner hub-light da dark-factory + rotação de token Cloudflare do site) classificado dono alheio/SWE Tier 4 com adendo na triagem da Autonoma — nenhum dotfile de token lido, nenhuma rotação/config executada; `impl/*` + `visual/154-157` preservadas intocadas.
- **`[EV]`** Spec 204 entregue (backend): import CSV+JSON aceita `assignee_id` opcional sob os mesmos guardas do create (membro da org + `TASK_ASSIGN` p/ outro usuário, deduplicados; falha aborta a importação) com notify best-effort de atribuição; UUID inválido no CSV pula a linha. Leg tasks **14/14** em PG18 fresco (contratos CSV+JSON estendidos, piso intacto); workspace test exit 0; clippy/fmt PASS; oráculo PASS (**162**).
- **`[NV]`** CI remoto + ACR do PR do ciclo 222; UI para informar o campo (payloads atuais omitem); decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas, itens de INBOX de outros donos).

## Estado verificado — 2026-12-12AC (ciclo 223: responsável no import pela UI, spec 205; append-only)

- **`[EV]`** Abertura: zero PRs p/ `dev`; promoção #830 MERGED pelo SWE (2026-12-12T05:37:28Z, `main=eaa36bd10` — ciclo 222 em produção); prod `ok=true` 7/7 pós-deploy; candidato de paridade de export morto na inspeção (o export CSV já emite `assignee_id`); axe `?error=` adiado pelo teto GOV 1/5 (≥225).
- **`[EV]`** Spec 205 entregue (frontend): seletor "Responsável no import" na página de tarefas reusando `assigneeOptions`; helper puro `withImportAssignee` injeta só nos itens JSON sem a chave (explícito/`null` preservados); CSV intocado; nenhum backend. Unit server **157** (4 casos novos do helper); e2e `workspace-import-json` **3 passed** no stack local real com asserts no banco (injeta a selecionada, preserva `null`); captura depois inspecionada e par antes/depois versionado.
- **`[NV]`** CI remoto + ACR do PR do ciclo 223; seletor para o import CSV (coluna segue fonte única, por desenho); decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas, INBOX de outros donos).

## Estado verificado — 2026-12-12AD (ciclo 224: responsável no import CSV, spec 206; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #833 MERGED pelo SWE (2026-12-12T11:06:45Z, `main=ba31c7927` — ciclo 223 em produção); prod `ok=true` 7/7; tags 0; persistência de auditoria pontuada abaixo do candidato CSV-picker (migração+RLS+endpoint); GOV `?error=` segue vedado pelo teto 1/5 até o 225.
- **`[EV]`** Spec 206 entregue: campo opcional `assignee_id` no multipart do import CSV (default das linhas sem coluna sob os guardas da spec 204; inválido ⇒ 422 sem criar) + UI anexa o campo quando o seletor da spec 205 está preenchido; JSON intocado. Leg tasks **14/14** (fases novas no fn CSV, piso intacto); workspace/clippy PASS; oráculo PASS (**162**); bun check/lint/unit **157**/build PASS; e2e local **4 passed** com assert no banco e captura depois inspecionada.
- **`[NV]`** CI remoto + ACR do PR do ciclo 224; persistência de auditoria (ciclo futuro); decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas, INBOX de outros donos).

## Estado verificado — 2026-12-12AE (ciclo 225: axe nas variantes ?error= do login, spec 207; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #836 MERGED pelo SWE (2026-12-12T12:46:11Z, `main=13d9a8d4c3` — ciclo 224 em produção); prod `ok=true` 7/7; tags 0; teto GOV 1/5 reabre neste ciclo (último GOV = 220).
- **`[EV]`** Spec 207 entregue (só teste): caso sessionless novo no spec tardio de axe auditando `/login?error=session_expired` e o fallback SSO com zero violações exigidas; nenhum código de produto muda. E2e local do arquivo **5 passed** (29 audits/sem achados nas variantes); lint/check PASS; oráculo PASS (**162**). Incidente local registrado: fila global do wrapper de cargo travou o mint do setup — escape documentado `CARGO_QUEUE_OFF=1` só no processo local.
- **`[NV]`** CI remoto + ACR do PR do ciclo 225; mensagens pós-submit do form de login (fora do escopo); persistência de auditoria (candidato futuro); decisões SE herdadas (tag, RLS runtime, agregador, ponte/harnesses, limpeza de preservadas, INBOX de outros donos).
## Estado verificado — 2026-12-12AE (ciclo 226: paginação backward de DMs, spec 208; append-only)

- **`[EV]`** Abertura: zero PRs abertos; promoção #836 MERGED pelo SWE 2026-12-12T12:46:11Z (`main=13d9a8d4c` — ciclo 224 em produção); prod `ok=true` 7/7; tags 0; worktree 225 ativa intocada (spec 207 é dela; este ciclo é a spec 208 na branch própria); `impl/*` + `visual/154-157` preservadas. Candidatos do pacote Seed pontuados: DM-before 720/3125 > IdP→tenant 192 (claim `[NV]`) = carga 192 (host externo `[NV]`) > SECURITY DEFINER prep 90 (flip Tier 4).
- **`[EV]`** Spec 208 entregue: cursor `before` exclusivo na listagem de DMs (espelho do `after`, 422 inválido/combinado, guard de participante e `TenantTx` idênticos) + botão "Carregar mensagens antigas" com prepend deduplicado e scroll preservado; sem migração. Leg `dms` **25/25** em PG18 fresco (contrato novo de caminhada backward); workspace/clippy/fmt/deny PASS; oráculo PASS (**163**); bun check/lint/unit **158**/build PASS; capturas antes/depois headless pareadas inspecionadas (antes: DM 06 sem botão; depois: botão + DM 01 após clique).
- **`[NV]`** CI remoto + ACR do PR do ciclo 226; tag/release, flip RLS ADR-0006, envs de bootstrap em produção, fiação IdP→tenant, IdP real e carga 2vCPU/4GB seguem com o SWE (Tier 4)/ciclos futuros.

## Estado verificado — 2026-12-12AF (ciclo 227: fiação IdP→tenant, spec 209; append-only)

- **`[EV]`** Abertura: #839 OPEN/GREEN na fila do SWE (drenagem sem mêscla de `main`); 0 PRs p/ `dev`; preservadas `impl/*` intocadas; candidato IDP-227a 432/3125 eleito (carga 360 preterida — validação segue `[NV]` sem host; GOV vedado pelo teto 1/5).
- **`[EV]`** Spec 209 entregue: claim de organização do IdP configurável (`FLORA_OIDC__IDP_ORG_CLAIM`, default off) extraída do token verificado; callback resolve tenant somente com membership no DB (seletor ≠ prova) e emite sessão org-scoped com `organization_id`+`next_step=authenticated`; fallback nil byte-idêntico nos demais casos; sem migração. Leg `auth` **34/34** em PG18 fresco (3 contratos novos); workspace 212 passed; clippy/fmt/deny PASS; oráculo PASS (**166**, `auth` 31→34 — a base 31 veio da reconciliação #838); bun check/lint/unit **158**/build PASS.
- **`[NV]`** CI remoto + ACR do PR do ciclo 227; claim real do IdP em produção (confirmar nome/shape antes de ligar a env); fluxo OIDC em browser; tag `v0.39.0`, flip RLS ADR-0006, envs de bootstrap em produção e carga 2vCPU/4GB seguem escalados ao SWE.

## Estado verificado — 2026-12-12AG (ciclo 228: harness de carga Seed, spec 210; append-only)

- **`[EV]`** Abertura: #843 MERGED pelo SWE 17:40:49Z (227 em produção, probes 200); 0 PRs abertos; preservadas intocadas; LOAD-228a 360/3125 eleito (prep SECURITY DEFINER 96, races do 226 128, auditoria/tupla 72; GOV vedado pelo teto 1/5).
- **`[EV]`** Spec 210 entregue: harness k6 versionado a partir do desenho 031 (§5.6 + thresholds A1/A2, correções C2) com runner fail-closed (ALLOW_LOAD, recusa de produção, caps RATE/DUR/VUs, token só por env com fingerprint, exit 99 propagado) + runbook com regra `[NV]`; sem toque em produto/gates/CI. Sondas locais verdes: sintaxe (bash -n/node --check), 5 recusas rc=2, stub com wiring completo (args/env/arquivo, token fora do stdout); path-policy PASS; oráculo PASS (**166**).
- **`[NV]`** Corrida real de carga (host 2vCPU/4GB + gerador off-box) — comando exato no runbook, passo escalado; CI remoto + ACR do PR do ciclo 228; tag `v0.39.0`, flip RLS ADR-0006 e envs de bootstrap em produção seguem com o SWE.

## Estado verificado — 2026-12-12AH (ciclo 229: hardening da claim IdP, spec 211; append-only)

- **`[EV]`** Abertura: #846 MERGED pelo SWE 19:07:25Z (228 em produção); 0 PRs abertos; sessão concorrente `rt004b-flip` sem heartbeat no ledger e paths disjuntos (bugs/d15) — preservada intocada; ADV-229a 200/3125 eleito (races do 226 128, prep SECURITY DEFINER 96, auditoria/tupla 72; GOV vedado até o 230).
- **`[EV]`** Spec 211 entregue: advisories determinísticos da ACR do 227 fechados — `validate()` rejeita nomes reservados de claim (fail-fast no startup em vez de feature silenciosamente morta), contrato claim-ausente assevera a sessão nil persistida + fase não-mapeada com fallback idêntico, e `login()` limpa `workspaceId` stale. Nenhum comportamento bem-sucedido muda; pisos inalterados. Leg `auth` **34/34** em PG18 fresco; workspace **215** passed (units novas de validate); clippy/fmt/deny PASS; oráculo PASS (**166**); bun check/lint/unit **159**/build PASS.
- **`[NV]`** CI remoto + ACR do PR do ciclo 229; timing-oracle do resolver (aceito na ACR do 227); tag `v0.39.0`, flip RLS ADR-0006, envs de bootstrap em produção e corrida real de carga seguem escalados ao SWE.

## Estado verificado — 2026-12-12AI (ciclo 230: races catch-up×load-older em DMs, spec 212; append-only)

- **`[EV]`** Abertura: #850 MERGED pelo SWE 20:25:02Z (229 em produção); 0 PRs abertos; sessão concorrente `rt004b` encerrada (commits em `dev`); DM-RACE-230a 128/3125 eleito (prep SECURITY DEFINER 96, auditoria/tupla 72; GOV sem candidato que passe o filtro do Anexo F).
- **`[EV]`** Spec 212 entregue (1 arquivo, +40/−1): exclusão mútua catch-up×load-older com deferimento + re-disparo único no `finally`, drenagem síncrona pós-`tick()` dos buffers com ressync do preview, e compensação de scroll no banner de erro. Fluxos normais byte-idênticos. Gates: svelte-check 0/0, lint limpo, unit server **159**, build OK; oráculo PASS (**166**, inalterado); path-policy PASS.
- **`[NV]`** Reprodução das corridas em browser real (timing-dependent — prova estrutural registrada); CI remoto + ACR do PR do ciclo 230; preparação SECURITY DEFINER (ADR-0006), tag `v0.39.0`, envs de bootstrap em produção e corrida real de carga seguem escalados.

## Estado verificado — 2026-12-12AJ (ciclo 231: preparação SECURITY DEFINER p/ ADR-0006, spec 213; append-only)

- **`[EV]`** Abertura: #850 MERGED pelo SWE 20:25:02Z (229 em produção); 0 PRs abertos; SECDEF-231a 96/3125 eleito (auditoria/tupla 72; GOV sem candidato que passe o filtro).
- **`[EV]`** Spec 213 entregue: migration com 7 funções `flora_lookup_*` definer (owner dedicado `flora_secdef` BYPASSRLS, `REVOKE PUBLIC`, grants guardados), rewiring dos 6 métodos pool correspondentes + método dedicado de password-auth, seção autoritativa no bootstrap de roles — **sem flip de pool/credencial** (Tier-4 preservado). Contrato novo sob `SET LOCAL ROLE` sem GUC verde; legs `tenant_isolation` **10/10** e `auth` **34/34** em PG18 fresco; clippy/fmt/workspace verdes; oráculo PASS (**167**, `tenant_isolation` 9→10).
- **`[NV]`** CI remoto + ACR do PR do ciclo 231; ordenação migration↔bootstrap em instalação de produção (mitigada por guardas + seção autoritativa); escritas pool seguem bloqueadoras do flip (ciclo próprio); tag `v0.39.0`, envs de bootstrap em produção e corrida real de carga seguem escalados.
