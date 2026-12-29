# ROADMAP — Flora

**Atualizado em:** 2026-11-17 (ciclos 011–046; 044 Seed closure + ADRs 0004–0006, 045 fix cross-tenant, 046 auth hardening). ADR-0003 rege push/PR/merge como decisão de máquina sob gates determinísticos.  
**Norte:** alternativa self-hosted viável ao Macro para PMEs em VPS barata (Rust + PostgreSQL, Svelte 5; Tauri futuro), com debloat e operação enxuta.  
**Fonte de verdade operacional:** código, `Cargo.toml`, `.github/workflows/`, `.specify/memory/constitution.md`, `specs/001-033`, `.specify/assessments/003-033`, `OBJETIVO.md`.  
Itens “verificados” exigem evidência executada; caso contrário marcar NV.

## 1) Visão e horizonte

- **Produto:** workspace colaborativo self-hostable (AGPL-3.0), núcleo Rust+Postgres, UI Svelte 5, evolução para Tauri.
- **Perfis de implantação:** **Seed** (VPS barata, mínimo viável) → **Sprout** → **Grove** → **Forest**.
- **Estratégia:** monólito modular, Postgres-first, componentes opcionais, fatias verticais verificáveis; evitar paridade/complexidade do Macro no curto prazo.

## 2) Estado consolidado (2026-11-15)

| Trilha | Estado | Evidência resumida |
|---|---|---|
| Governança/SpecKit | Em andamento (maduro) | Constituição v1.3.0; specs 001-009; assessments 003-009 (go) |
| Direção estratégica | Atualizada | Norte “alternativa ao Macro para PMEs em VPS barata”, MVP 80/20 e debloat documentados |
| Baseline determinística Rust (local) | Parcialmente verificada | `cargo fmt --check`, `cargo check -p flora-api -p flora-core -p flora-tests`, `test -p flora-core --lib` (8), `test -p flora-tests --lib` (56 pass, 5 ignored) ok |
| Select-org DB-backed (local/CI config) | Parcialmente verificado | 5 testes `#[ignore]` passaram localmente em Postgres 18; job `db-tests` adicionado em `.github/workflows/rust.yml` (execução remota PR: NV) |
| Smoke integrado dev (`select org → workspace → task`) | Evidenciado (PG18, ciclo 010) | rc=0 em stack PG18 isolada (alt-port por conflito externo em 5432; mesmo fluxo migrate/seed/bootstrap/test-flora.sh); compose/docs alinhados para `uuidv7` nativo |
| Frontend canônico (`apps/frontend`) | Scaffold + fatia mínima (checks verdes, 010) | Fluxo auth→org→workspace→task (009) + verificação determinística local `check/lint/test:unit(server)/build` ok (010); paridade/contratos ampliados NV |
| Núcleo de produto (auth/tenancy, chat, tarefas, arquivos, busca, notificações, realtime) | Parcial e heterogêneo | Rotas/serviços/modelos existem; P0s em segurança/tenancy consistente, compatibilidade dev, wiring e completude de fluxos |

## 3) Marcos concluídos / em andamento

- [x/~] Workspace Rust e crates de domínio/serviço estabelecidos; `flora-api` como entrypoint real.
- [x] Ciclos 003-008: PKCE/baseline, compose dev, hardening JWT/tenant, `select-organization` + rotação jti, testes contrato CI-safe e bootstrap de smoke dev (PRs #204–#211, CI verde, mergeados em `dev`).
- [x/~] Ciclo 009: testes DB-backed env-gated/`#[ignore]` para `select-organization`, job CI `db-tests` (Postgres), smoke integrado evidenciado (rc=0, alt-port/pg18) e fatia mínima frontend (PR #212, mergeado).
- [x] Ciclo 010: compose/docs reconciliados para PostgreSQL 18 (`uuidv7` nativo, sem editar migração aplicada), `docs/dev-smoke.md` corrigido (token bootstrap), smoke integrado rc=0 em stack PG18 equivalente (alt-port por conflito externo), checks determinísticos frontend ok (`check/lint/test:unit server/build`) e artefatos SDD/validação/release criados. **PR #213 mergeado, CI verde.**
- [x] Ciclo 011: contrato `POST /tasks` (description/assignee_id), `ApiError` tipado no frontend, `setOrganization` limpa flags, guard `/tasks`, testes determinísticos e override de portas documentado. **PR #214 mergeado, CI 6/6 verde; `dev@598f08152` sincronizado/espelhado.**
- [x] Ciclo 012: session authority DB-backed (`jti`) nos extractors HTTP, preservação de corpo 401 no cliente, cobertura DB + CI. **PR #215 mergeado, CI 6/6 verde.**
- [x] Ciclo 013: fatia REST `workspace→canal→mensagem` (listar/criar canais, post/list com `thread_id`, path tenancy), wiring frontend mínimo, testes DB-gated messaging + CI. **PR #216 mergeado, CI 6/6 verde.**
- [x] Ciclo 014: autoridade de sessão DB-backed no handshake `/ws` + alinhamento de path/transporte/protocolo mínimo no frontend, testes DB-gated websocket + CI. **PR #217 mergeado, CI 6/6 verde.**
- [x] Ciclo 015: realtime mínimo/catch-up para mensagens persistidas (slice A) — cursor `after` determinístico, hub/eventos canônicos in-process pós-commit, assinaturas/fanout WS e convergência frontend idempotente. **PR #218 mergeado, CI 6/6 verde.**
- [x] Ciclo 016: hardening Seed/VPS (slice C) — pool/init único, search/messaging opcionais com degradação, readiness DB-aware, compose profiles/limites/healthchecks, alinhamento `FLORA_*`/docs e notas mínimas de backup/restore. **PR #219 mergeado, CI 6/6 verde.**
- [x] Ciclo 017: upload/download binário seguro (slice B) — migração `files.workspace_id`, upload/download em streaming com storage local contido, checksum SHA-256, limites/validação básica, authz/tenant e alinhamento FE/API. **PR #220 mergeado, CI verde.**
- [x] Ciclo 018: hardening de arquivos + contratos DB-gated (slice A1) — validação `workspace_id ∈ org` em upload/metadata, endurecimento de multipart/erros, alinhamento FE e testes DB-gated (PG descartável + storage temporário) para happy path, isolamento/authz, validações, deleção/legacy. **PR #221 mergeado, CI verde.**
- [x] Ciclo 019: wiring essencial busca/notificações (slice S1) — migração `messages.search_tsv` + GIN, fallback PG FTS em `/api/v1/search` sem Meilisearch (contrato preservado, tenant-safe), notificação in-app `Reply` best-effort em respostas de thread e contratos DB-gated (PG descartável). **PR #222 mergeado, CI verde.**
- [x] Ciclo 020: extensão PG FTS para tarefas/arquivos e notificação de atribuição (slice S1) — migração `tasks/files.search_tsv` + GIN, fallback PG multi-entidade `message|task|file` (contrato preservado, tenant-safe, Meilisearch inalterado), `Assignment` best-effort em transição efetiva de assignee e contratos DB-gated (PG descartável). **PR #223 mergeado, CI verde.**
- [x] Ciclo 021: contrato tri-state de unassign/atribuição de tarefas + dedup de notificação `Assignment` e hardening/contratos DB-gated do fallback PG de busca, com decisão explícita de precedence/paridade Meilisearch (indexação task/file diferida). **PR #224, CI verde, mergeado** (`dev@b5be7d16f`).
- [x] Ciclo 022 (PR #225, CI verde, mergeado em `dev@a85e2020f`): dedup idempotente DB-enforced de notificações não lidas, degradação fail-open Meilisearch→PG FTS com contrato explícito, e expansão de CI `db-tests` (search/notifications/files). Freshness/paridade de indexação Meilisearch adiada (023).
- [x] Ciclo 023 (PR #228, CI verde, mergeado em `dev@52160a539`): contrato de busca Postgres-autoritativa (`source: "postgres"`, Meilisearch dormente), normalização de separadores em FTS e contratos DB-gated; prepara o Seed verificável.
- [x] Ciclo 024 (PR #230, CI verde, mergeado em `dev@bf1766cb`): verificação real do ID token OIDC (JWKS/`iss`/`aud`/`exp`/`nonce`, allowlist de redirect, identidade por `sub`) com contratos determinísticos.
- [x] Ciclo 025 (PR #231, CI verde, mergeado em `dev@d09d39c1`): ADR-0001 de reconciliação Seed, LICENSE/NOTICE completos, `deny.toml`, README mechanism-neutral.
- [x] Ciclo 026 (PR #232, CI verde, mergeado em `dev@9a60766f`): gate Seed executável em CI (fmt/clippy/cargo-deny), `deny.toml` com `AGPL-3.0-or-later`, constituição v1.3.0 mechanism-neutral, deps OTel fantasmas removidas.
- [x] Ciclo 027 (PR #234, CI verde, mergeado em `dev@044f40c6`): retirada do adapter PGMQ/Valkey não conectado, `TraceLayer` sem custo, drift documental fechado.
- [x] Ciclo 028 (PR #236, CI verde, mergeado em `dev@4ecf1459`): FASE 0 closure (cargo-vet informativo + dependency-review + OSV), smoke com JWT fresco, drift corrigido.
- [x] Ciclo 029 (PR #238, CI verde, mergeado em `dev@b8972c0e`): clippy `--all-targets`, ADR-0002, drift 028 e smoke integrado rc=0 (JWT fresco, portas isoladas).
- [x] Ciclo 030 (PR #240, CI verde incl. e2e-browser, mergeado em `dev@ab3fc007`): 1 e2e smoke Chromium (`retries: 0`), minter feature-gated, drift documental corrigido.
- [x] Ciclo 031 (PR #242, CI verde, mergeado em `dev@aaa45536`): versão centralizada + release.yml tag-only/SBOM (sem tag), drift documental fechado.
- [x] Ciclo 032 (PR #244, CI verde, mergeado em `dev@cecaf686`): allowlist CORS backend + drift documental; ADR-0002 #2 segue NV.
- [x] Ciclo 033 (PR #246, CI verde, mergeado em `dev@f89678d5`): busca no header ligada ao backend verificado + drift documental; ADR-0002 #2 segue NV.
- [x] Ciclo 034 (PR #248, CI verde, mergeado em `dev@23ca350c`): ADR-0002 #2 atendido (guard WS + URLs runtime + prova T8); #1/#3/#4 seguem NV.
- [x] Ciclos 035–038 (PRs #241–#255, CI verde, mergeados em `dev@c177caa46`): ver evidência nos commits; ADR-0003 passou a reger merge como decisão de máquina sob 4 required checks.
- [x] Ciclo 039 (2026-11-17): restore drill executado (runbook 032) — B1–B9 PASS, 12/12 contagens iguais, `test-flora.sh` `rc=0`, RTO 97 s, caps 1 vCPU/1 GB enforcement confirmado. NV-1 do Seed backup fechado localmente. Sem código/deploy/tag. Ver `.specify/validations/039-restore-drill/` e `docs/research/2026-11-17-039-restore-drill-80-20.md`.
- [x] Ciclo 040 (2026-11-17): remoção de `apps/web` (5.844 arquivos/43 MB) + 2 e2e mortos; `KanbanBoard` real (props + PATCH status) com módulo puro testável; non-regression provado nos 4 gates frontend (30→36 testes). Ver `specs/040-seed-ui-debloat/` e `docs/research/2026-11-17-040-seed-ui-debloat.md`.
- [x] Ciclo 041 (2026-11-17): debloat Rust — remover 4 deps dead + 2 members órfãos (−34 pacotes/−369 linhas do Cargo.lock, zero adições); gates idênticos ao baseline. Ver `specs/041-rust-dead-crates/` e `docs/research/2026-11-17-041-rust-debloat.md`.
- [x] Ciclo 042 (2026-11-17): `GET /api/v1/roles` real (tenancy da sessão + gate `OrgRead|OrgAdmin` + DTO sem vazamento) com helper puro e 3 testes. Ver `specs/042-real-rbac-list/` e `docs/research/2026-11-17-042-real-rbac.md`.
- [x] Ciclo 043 (2026-11-17): manifesto `/llms.txt` sem drift de tenancy (org vem da sessão, não de header) + teste de ausência. Ver `docs/research/2026-11-17-043-manifest-tenancy-drift.md`.
- [x] Ciclo 044 (2026-11-17): Seed verification closure — ADRs 0004–0006 (roles/RLS/rollout, enforcement EVOLUTIVO), 5 contratos DB reais (workspace/tasks), 2 bugs corrigidos (Member perms, soft-delete). Ver `docs/research/2026-11-17-044-seed-verification-closure.md`.
- [x] Ciclo 045 (2026-11-17): bug cross-tenant em `POST /tasks` fechado (`workspace_id` do body validado contra a org da sessão); módulo `tenant.rs` compartilhado + contrato `db_task_cross_org_workspace_rejected`. Ver `docs/research/2026-11-17-045-cross-tenant-workspace-fix.md`.
- [x] Ciclo 046 (2026-11-17): auth hardening — handlers RBAC autenticados (R1) + logout real revogando só a sessão atual (C2); contrato DB de replay → 401. Ver `docs/research/2026-11-17-046-auth-hardening.md`.
- [ ] Ciclo 047 (candidato): R2 (revalidar membership em 7 handlers), R3 (`thread_id`), 404s frontend, converter stub `contract/rbac.rs`; promover contratos a legs `db-tests` e wrapper RLS exigem autorização SE. FASE 7 Documents segue adiado.
- [~] Frontend Svelte 5 canônico com lacunas de contrato/fluxo; `apps/web` **removido** no 040.

## 4) Backlog priorizado (80/20)

### P0 — Seed utilizável e seguro (concluído e verificado em 2026-11-16)
1. **Busca/notificações (consolidação):** paridade mínima `task/file` no modo Meilisearch via wiring de indexação/mutações ou contrato explícito de degradação/rebuild/reindex determinístico; endurecer idempotência/dedup e cobertura de concorrência/transições de atribuição com contratos DB-gated.
2. **Arquivos (residual):** quota agregada concorrente/transacional, consistência avançada de purge/cleanup storage↔DB e ampliação de cobertura DB-gated de bordas.
3. **Realtime/resiliência complementar:** lacunas remanescentes do slice 015 (revalidação pós-handshake, `/messages/sync`/replay ampliado, multi-cliente/e2e, semântica de deleção/catch-up).
4. **Operabilidade/validação Seed:** carga/OOM e restore em 2vCPU/4GB, enforcement de limites compose, matriz opcional de serviços em CI/dev.
5. **Fatia vertical e2e mínima:** consolidar `workspace → canal → mensagem`/tarefas/arquivos com evidência em dev/CI (incl. browser quando viável).

### P1 — Consolidação do Seed
6. **Postgres-first opcionalidade:** FTS/jobs/realtime simples; tornar Valkey/Meilisearch/OIDC realmente opcionais por perfil.
7. **Qualidade/integração:** estabilização frontend (lint/check/build/tests), testes integração/contrato com serviços e gates CI relevantes.
8. **Operabilidade e higiene:** health/readiness reais, limites, observabilidade mínima, backup/restore; reconciliar README/spec tasks e destino de `apps/web`.

### P2–P3 — Produto e expansão controlada
9. Docs/notas leves, permissões finas, import/export, digest/email opcional; ajustes UX PME.
10. Sprout/Grove/Forest e módulos pesados/opcionais apenas com necessidade/demanda comprovada.

## 5) Debloat: mapa keep/replace/defer (resumo)

- **Keep/build (core):** org/workspace/usuários, canais/mensagens, tarefas leves, arquivos básicos, busca simples, notificações in-app, auth/RBAC básico.
- **Replace/simplify:** OpenSearch→Postgres FTS (default), Kafka/filas complexas→Postgres/jobs simples, FusionAuth pesado→auth embutida/OIDC opcional, storage cloud-shaped→local default/S3 opcional, microsserviços→monólito modular.
- **Defer/drop (Seed):** email cliente completo, calls/transcrição, CRM/databases genéricas, canvas, agentes/memória/rotinas, integrações profundas, paridade Macro.

## 6) Critérios para avançar

- **Seed utilizável (MVP P0):** auth/tenancy consistente + fluxo núcleo e2e verificável (mensagem ou tarefa) em ambiente dev reprodutível e compatível com documentação, com evidência rastreada; perfil operável em VPS modesta.
- **Sprout/Grove/Forest:** após Seed estável e necessidade comprovada de componentes/performance/escala.

## 7) Fora de escopo até decisão explícita

- Paridade com Macro; superfícies/integrações P2–P3 como requisito do Seed.
- Dependências proprietárias obrigatórias ou stack pesada para VPS barata.
- Reuso de código incompatível com AGPL ou engenharia reversa não autorizada.
- Deploy/produção, publicação de tag/release, segredos ou serviços pagos sem autorização. Push/PR/merge são decisão de máquina sob gates determinísticos obrigatórios (ADR-0003) e não exigem autorização humana.

## Estado verificado — 2026-11-17T13:42Z (append-only)

- Âncora real `dev@04bf70bdd`; `check_gate_integrity.py` PASS. Contagens por `find`: specs=37 (até `042`), assessments=34, validations=33, releases=33, bugs=4, research=135.
- As seções anteriores registram ciclos até `046`, mas `specs/` para em `042`: ciclos `043-046` têm validação/release sem spec — dívida de fase, não ciclo em voo (árvore limpa, release `046` presente).
- `plan.md` ausente em `025-042`; nenhum `analyze.md`/`converge.md` no repo; `feature.json`/`STATE.md` ausentes. Não há spec ≥088, portanto a exigência de `analyze.md`+`converge.md` é N/A hoje.
- Decisão A (alvo): GitHub Actions + `gh` + `check_gate_integrity.py` permanecem autoritativos; nenhum artefato da factory `aa7600d` foi importado.
- **[NV]** CI/PR/branch protection ao vivo não verificados. Nenhum merge, auto-merge, tag ou deploy realizado nesta sessão.

## Estado verificado — 2026-11-17T14:34Z (append-only)

- Âncora `github/dev@4ae58ccd2`; `check_gate_integrity.py` PASS. Contagens por `find` nesta base: specs=38, assessments=35, validations=30, releases=30, bugs=4, research=132.
- Ciclo 048 corrige `AGENTS.md`: 5 membros + raiz (6 manifests `flora*`) e toolchain `1.98.1`; nenhuma regra, gate ou permissão alterada.
- Base `github/dev` não contém os ciclos 044–046 presentes no `dev` local; por isso `specs/` para em 042 e as contagens diferem da sessão anterior. Nenhum trabalho alheio foi reescrito.
- **[NV]** CI/branch protection/PRs ao vivo não verificados. Sem merge, auto-merge, tag, deploy ou force-push.

## Estado verificado — 2026-11-17T15:39Z (append-only)

- Âncora `github/dev@55363b3ca`; `check_gate_integrity.py` PASS; gates Rust/frontend todos exit 0.
- Ciclo 049 remove o transporte morto de telemetria no frontend (`logger.ts` local-only, contrato 002 atualizado, teste no projeto `server`): zero chamadas de rede, zero 404s.
- PR #263 MERGED e PR #262 DIRTY (conflito alheio, não tocado). Sem merge/auto-merge/tag/deploy/force-push nesta sessão.
- Próximos candidatos: C4 (3.75), C5 (2.08, decisão de dono), C6 (0.80, autorização SE). **[NV]** para estados remotos finais.

## Estado verificado — 2026-11-17T16:20Z (append-only)

- Âncora `github/dev@b3bfda505`; `check_gate_integrity.py` PASS; gates Rust/frontend exit 0.
- Ciclo 050 corrige C25: `classify_endpoint` reconhece os paths montados sob `/api/v1`, devolvendo os limites específicos de login/refresh/invite; 4 testes novos (Rust 115 passed).
- Base atual já contém os ciclos 047/048/049 mergeados; nenhum PR aberto no início deste ciclo.
- Próximos: N3 (4.0), C4 (3.75), C5 (2.08, decisão de dono), C6 (0.80, autorização SE). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-17T17:35Z (append-only)

- Âncora `github/dev@b3bfda505`; `check_gate_integrity.py` PASS; gates Rust/frontend exit 0.
- Ciclo 051 encerra C4 pela via mínima: remoção da UI de convite sem backend. Nenhum endpoint criado; nenhuma decisão de autorização tomada. Spec 002 marcada, não reescrita.
- PR #265 (ciclo 050) aberto e `CLEAN` nesta base; não tocado. Sem merge/auto-merge/tag/deploy nesta sessão.
- Próximos: tag `osv-scan@v2` (6.0, validade **[NV]**), C5 (2.08, decisão de dono), N3 (1.5), C6 (0.80, autorização SE).

## Estado verificado — 2026-11-17T23:44Z (append-only)

- Âncora `github/dev@01d822205`; `check_gate_integrity.py` PASS (4 required checks, pisos 43).
- Ciclo 052 fecha o item "tag `osv-scan@v2`" do 051: `osv-scan.yml:14` passa a `@v2.7.1`. Tag verificado em duas fontes primárias; job continua advisory (não required), sem ADR-0003 alterado.
- PR de `feature/052-osv-scan-ref-pin` → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- Próximos: C25b (2.0), V1 (1.25), N3 (1.0), C5 (decisão de dono), C6 (autorização SE). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T00:10Z (append-only)

- Âncora `github/dev@22f16d6ac`; `check_gate_integrity.py` PASS (4 required checks).
- Ciclo 053 eleva a CI: cobertura de 44→50 contratos DB com dois legs novos no job existente (`tasks` 4, `workspace` 2). Guardião passa a 8 pisos / 49 total.
- Verificação local com DB real isolado confirmou 50 testes executados; PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- Próximos: V1 (fail-open, 1.25), N3 (1.0), C5 (decisão de dono), C6 (autorização SE). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T01:13Z (append-only)

- Âncora `github/dev@dd982cadc`; `check_gate_integrity.py` PASS (4 required checks, 8 pisos/49).
- Ciclo 054 fecha V1: `run_leg` falha antes do cargo sem env de DB; guardião detecta remoção futura das linhas de env. CI verde agora implica testes reais.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- Próximos: auth floor 12→13, N3 (1.0), C5 (decisão de dono), C6 (autorização SE). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T01:49Z (append-only)

- Âncora `github/dev@d5d7ef5d`; `check_gate_integrity.py` PASS (4 required checks, 8 pisos/50).
- Ciclo 055 remove a última folga de piso: auth 12→13 (13 testes descobertos e executados). Guardião valida em lockstep; mutação prova a rejeição.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- Próximos: ADR drift 43→50 (5.0, governança), índice docs (3.33), N3 (1.0), C5/C6 (autorização). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T02:29Z (append-only)

- Âncora `github/dev@94fcf19ca`; `check_gate_integrity.py` PASS (4 checks, 8 pisos/50).
- Ciclo 056 fecha a dívida de índice: research (135 docs) passa a ter entrada verificada, e `PROGRESSO.md` registra estado datado. Correções pós-verificação aplicadas e confirmadas.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- Próximos: ADR drift (5.0, escalado por aprovação), N3 (1.0), C5/C6 (autorização). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T02:48Z (append-only)

- Âncora `github/dev@97838cd9c`; `check_gate_integrity.py` PASS com total derivado de `FLOORS`.
- Ciclo 057 elimina a duplicação de verdade na saída do guardião; mutação com 9º piso prova a adaptação automática do texto.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- Próximos: ADR drift (5.0, escalado), root `index.md` (2.5), N3 (1.0), C5/C6 (autorização). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T03:08Z (append-only)

- Âncora `github/dev@58921a337`; `check_gate_integrity.py` PASS (total derivado de FLOORS).
- Ciclo 058 cria `index.md` na raiz, fechando o último ponto de entrada ausente do Bloco 4. Índice sem duplicação de contagens; links 8/8 válidos.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- Próximos: ADR drift (5.0, escalado), falso positivo local (1.875), N3 (1.0), C5/C6 (autorização). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T03:31Z (append-only)

- Âncora `github/dev@2730fd2dd`; `check_gate_integrity.py` PASS (8 pisos/50).
- Ciclo 059 elimina o "passed" vazio local: sem env os contratos DB falham; com DB real os 50 testes passam. CI permanece fail-closed (054) e inalterada.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- Próximos: ADR drift (5.0, escalado), N3 (1.0), C5/C6 (autorização). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T03:54Z (append-only)

- Âncora `github/dev@262ac042f`; `check_gate_integrity.py` PASS (8 pisos/50 derivados).
- Ciclo 060 atualiza o estado verificado de `PROGRESSO.md` com contagens atuais (specs 51/230, assessments 48/197, validations 46/47, releases 46/46), preservando o histórico.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- **Escalados [NV]:** ADR-0003/0006 (maintainer) e N3 (FK/SE). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T04:11Z (append-only)

- Âncora `github/dev@7ed232c46`; `check_gate_integrity.py` PASS (8 pisos/50 derivados).
- Ciclo 061 remove código morto alinhado ao Princípio I: circuit-breaker nunca compilado, config e erro órfãos. Zero mudança de comportamento.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- **Escalados [NV]:** ADR-0003/0006, N3, C5/C6. **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T04:31Z (append-only)

- Âncora `github/dev@104c581f3`; `check_gate_integrity.py` PASS (8 pisos/50 derivados).
- Ciclo 062 consolida a fila escalada em `STATE.md`, evitando reavaliação e execução sem autorização. OSV permanece sem runs até o próximo cron semanal.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- **Escalados [NV]:** ADR-0003/0006, N3, C5/C6. **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T04:50Z (append-only)

- Âncora `github/dev@e1ff815bf`; `check_gate_integrity.py` PASS (8 pisos/50 derivados).
- Ciclo 063 fecha o último [NV] executável: scan OSV rodou com sucesso no pin `@v2.7.1`; sinal advisory operacional.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- **Escalados [NV]:** ADR-0003/0006, N3, C5/C6. **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T11:29Z (append-only)

- Âncora `github/dev@448090327`; `check_gate_integrity.py` PASS (8 pisos/51).
- Ciclo 064 fecha N3 em código e schema: papéis passam a ser resolvidos dentro da org da sessão; banco rejeita ponteiro cross-org/órfão. Deploy em produção segue **[NV]** e depende de auditoria local lá.
- PR → `dev/` com CI observada ao vivo antes do merge (ADR-0003).
- **Autorizados e enfileirados:** ADR text, C5 `RoleWrite`, C6 canário (sem produção). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T13:09Z (append-only)

- Âncora `github/dev@aef13277a`; `check_gate_integrity.py` PASS (8 pisos/51).
- Ciclo 065 fecha a divergência documental entre ADRs e gate; nenhum código/gate alterado.
- **Próximos autorizados:** C5 `RoleWrite`, C6 desenho de canário (sem produção). **[NV]** para CI/PRs ao vivo.

## Estado verificado — 2026-11-18T14:50Z (append-only)

- Âncora `github/dev@8d0cb64b0`; `check_gate_integrity.py` PASS (8 pisos/51).
- Ciclo 066 encerra os handlers placeholder de RBAC: agora há autoridade explícita (`RoleWrite`) e imutabilidade de builtins.
- **Próximo autorizado:** C6 — desenho de canário RLS com rollback, sem habilitar em produção. **[NV]** CI/PRs ao vivo.

## Estado verificado — 2026-11-19T01:58Z (append-only)

- Âncora `dev@cbad031b5` (= `github/dev`); `check_gate_integrity.py` PASS (8 pisos / 51), `--remote` OK para `dev`/`main`.
- O intervalo verificado neste repositório chega ao ciclo 067; o cabeçalho histórico "ciclos 011–046" permanece como registro da data em que foi escrito.
- Ciclo 068: documentação de estado atualizada por `find`; sem mudança em roadmap estratégico, gates, required checks ou produção.
- **[NV]** CI/PRs futuros, Forgejo e produção; merge apenas após CI verde observada ao vivo (ADR-0003).

## Estado verificado — 2026-11-19T04:22:55Z (ciclo 072; append-only)

- Âncora de início `dev@cdf50eaff`; `check_gate_integrity.py` PASS com 4 required checks e 8 pisos / 51 às `04:14:31Z`.
- Intervalo verificado ampliado para `specs/001`–`specs/070` (61 diretórios); assessments 58, validations 57, releases 57, bugs 4, research 137 (sem `index.md`).
- Ciclos 069 e 070 estão fechados; o cabeçalho histórico “ciclos 011–046” e a nota 01:58Z permanecem como registro das respectivas datas.
- **Fora do roadmap:** leg RBAC no CI (aprov maintainer) e emenda constitucional (maintainer) continuam escaladas **[NV]**.

### Correção append-only — 2026-11-19T04:23:44Z (ciclo 072)

O intervalo 001–070 da nota `04:22:55Z` permanece; as contagens finais após
artefatos 072 são 62 specs / 59 assessments / 58 validations / 58 releases /
4 bugs / 137 research (138 com `index.md`). Nada acima foi reescrito.

## Estado verificado — 2026-11-20 (ciclo 085; append-only)

- Âncora `feature/085-local-first-seed@38184fa50`; `check_gate_integrity.py` PASS (4 required checks, 8 pisos / 51).
- Contagens atuais por `find`: `specs/` 75 diretórios, assessments 72, validations 70, releases 70, bugs 4, research 137 (138 com `index.md`). Cabeçalho histórico “ciclos 011–046” e notas 01:58Z / 04:22:55Z / 23:12Z permanecem intactos.
- Ciclo 085 concluído localmente: bootstrap one-time com E2E real `201` → `409` e `GET /api/v1/tasks` `200` com token; rota pública documentada em `specs/085-local-first-seed/contracts/bootstrap.md`. Sem mudança no roadmap estratégico.
- **Exceção FR-012 (registrada):** bootstrap sem verificação de e-mail, somente em instalação vazia; nota em `docs/governance/2026-11-20-085-fr-012-bootstrap-sem-verificacao-email.md`.
- **Fora do roadmap / [NV]:** leg RBAC no CI (aprov maintainer), emenda constitucional, CI futuro, Forgejo e produção; merge apenas após CI verde observada ao vivo.

### Revalidação determinística — 2026-11-20T09:34Z

- Gate PASS e PR #309 com checks verdes, sem conflitos; branch `feature/085-local-first-seed` é a única não mesclada em `dev`.
- Contagens atuais: specs 75, assessments 72, validations **71**, releases **71**, bugs 4; research 137/138.
- Mesmo com `required_pull_request_reviews=null` na proteção de `dev`, a regra explícita deste prompt exige aprovador distinto; ausência de reviews mantém o PR aberto, sem auto-merge/force-push.

## Estado verificado — 2026-11-22 (ciclo 114; append-only)

- Recontagem via `find` (`feature/114-wcag-ci-guard`): `specs/` 104 diretórios (556 arquivos, `001`–`114`), `.specify/assessments/` 102 (428), `.specify/validations/` 100 (106 pré-`evidence.md`), `.specify/releases/` 100 (100), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 114 (`400/625`): blindagem WCAG 2.2 AA no `e2e-browser` + correções e auditoria em `/files` + `a11yAudit.ts` (issues `#373`..`#377`). Gate local `check_gate_integrity.py` PASS (10 legs / 77 pisos).
- Próximo candidato 80/20 mapeado (`300/625`): listagem `GET /api/v1/files?workspace_id=...` e persistência pós-reload em `/files`.
- **[NV]** CI remoto, ACR, modo escuro, staging real, Forgejo e produção; histórico preservado.

## Estado verificado — 2026-11-23 (ciclo 115; append-only)

- Recontagem via `find` (`feature/115-files-list-persistence`): `specs/` 105 diretórios (562 arquivos, `001`–`115`), `.specify/assessments/` 103 (433), `.specify/validations/` 101 (109 pré-`evidence.md`), `.specify/releases/` 101 (101), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 115 (`400/625`): endpoint `GET /api/v1/files` escopado por organização/workspace, contrato DB (`files: 6 -> 7`, 78 total), persistência em `/files`, E2E `t['files.empty']` e Briefing de Compreensão `tenant` (`#379`..`#383`), SemVer `0.7.16 -> 0.8.0`.
- Próximo candidato 80/20 mapeado (`240/625`): lookup de identidade real de autores no chat (ciclo 116).
- **[NV]** CI remoto, ACR, modo escuro, staging real, Forgejo e produção; histórico preservado.

## Estado verificado — 2026-11-23 (ciclo 116; append-only)

- Recontagem via `find` (`feature/116-chat-author-identity`): `specs/` 106 diretórios (568 arquivos, `001`–`116`), `.specify/assessments/` 104 (438), `.specify/validations/` 102 (112 pré-`evidence.md`), `.specify/releases/` 102 (102), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 116 (`240/625`): identidade real de autores no chat (`UserRepository::find_by_ids`, `resolve_sender_name`, `ChatLayout.svelte`, contrato `messaging: 4 -> 5`, 79 total, Briefing `tenant`, `#385`..`#389`), SemVer `0.8.0 -> 0.9.0`.
- Próximo candidato 80/20 mapeado (`240/625`): UI de notificações + ocultação/tratamento de cascas sem backend (`/dms` hardcoded e drawer de IA) ou tema escuro Tailwind v4 (ciclo 117).
- **[NV]** CI remoto, ACR, WS multi-usuário real em E2E, modo escuro, staging real, Forgejo e produção; histórico preservado.

## Estado verificado — 2026-11-23 (ciclo 117; append-only)

- Recontagem via `find` (`feature/117-notifications-ui-and-honest-navigation`): `specs/` 107 diretórios (573 arquivos, `001`–`117`), `.specify/assessments/` 105 (443), `.specify/validations/` 103 (116 com `evidence.md`), `.specify/releases/` 103 (103), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 117 (`240/625`): `/api/v1/notifications` escopado por organização (`ensure_member`, `404` fail-closed cross-org, `target_url`, `POST /read-all`), contrato `notifications: 5 -> 6` (80 total), central `/notifications`, badge reativo na sidebar, remoção de atalhos placeholder (`/dms` e drawer de IA), `/dms` honesto, Passos 6 e 7 E2E com WCAG 2.2 AA, CI remoto GREEN (`45174768424`, `45174768337`), ACR `APROVADO` e Briefing `tenant` (`#391`..`#395`, PR `#396`), SemVer `0.9.0 -> 0.10.0`.
- Próximo candidato 80/20 mapeado (`240/625`): alinhamento consistente de tema escuro Tailwind v4 (`@custom-variant dark`, ciclo 118) e UI CRUD de RBAC / endpoint HTTP para `HitlReceiptPort`.
- **[NV]** Tema escuro em navegador real, staging real, Forgejo e produção; histórico preservado.

## Estado verificado — 2026-11-23 (ciclo 118; append-only)

- Recontagem via `find` (`feature/118-oidc-callback-mock-idp-exchange`): `specs/` 108 diretórios (578 arquivos, `001`–`118`), `.specify/assessments/` 106 (448), `.specify/validations/` 104 (119), `.specify/releases/` 104 (104), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 117 follow-ups concluídos e mesclados em `github/dev@2ef8fd97e` (`PR #397` WCAG 2.5.3 badge + `PR #398` `.dark` Tailwind v4, persistência `flora.theme`, sidebar recolhida `#bits-s1`, `/files` reload e sub-fluxos granulares `/notifications` — `12/12` `WCAG 2.2 AA: sem achados`).
- Ciclo 118 (`2000/3125`, fecha `BF-01`): servidor IdP OIDC HTTP mock `MockOidcIdpServer` (`Ed25519`, Discovery, JWKS, PKCE `S256`) em `flora-tests/src/oidc_mock.rs`, troca extraída em `oidc.rs`, bloqueio `401` cross-subject e conta inativa em `auth.rs`, substituição dos stubs em `registration.rs`, `2` contratos DB (`auth: 23 -> 25`, `82` total) e Briefing `auth` (`#399`..`#402`), SemVer `0.10.0 -> 0.10.1`.
- Próximo candidato 80/20 mapeado: UI CRUD de RBAC/papéis (`BF-02`), endpoint HTTP para `HitlReceiptAdapter` (`BF-03`) ou seletor de tema em `/settings` (`BF-04`).
- **[NV]** CI remoto do PR 118, ACR independente, Zitadel externo real, staging real, Forgejo e produção; histórico preservado.


### Adendo Rodada 2 — 2026-11-23 (ciclo 118, append-only)

- Remediação ACR PR `#403` (`72547119`): `set_oidc_subject_if_absent` atômico (`flora-core`), `email_verified == Some(true)`, `oidc_http_client()` (`Policy::none()` + timeouts `5s`/`10s`), validação de `issuer` no Discovery + `validate_jwks_uri` estrita, sanitização de erros `Error::OidcProvider` e remoção de `base64` em `flora-tests/Cargo.toml` (`task-1323`: `flora-api` `50`, `contract::auth::db_` `25/25`, `check_gate_integrity.py` PASS `82` total). **[NV]**: ACR Rodada 2, CI remoto pós-remediação e Zitadel externo real.


## Estado verificado — 2026-11-24 (ciclo 119; append-only)

- Recontagem via `find` (`feature/119-rbac-roles-admin-ui` sobre `github/dev@42c38bf52`): `specs/` `109` diretórios (`583` arquivos, `001`–`119`), `.specify/assessments/` `107` (`453`), `.specify/validations/` `105` (`122`), `.specify/releases/` `105` (`105`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- Ciclo 119 (`1280/3125`, UI CRUD de papéis RBAC de `BF-02` fechada): `RoleItem`/`utils/roles.ts`/`api/roles.ts`/`RoleStore.svelte.ts` (`9/9` Vitest), `RoleManager.svelte` + `pt-BR.ts` em `/settings` (papéis nativos somente leitura e CRUD completo em personalizados com isolamento multi-contexto), ajuste WCAG em `layout.css` (`:root --primary`/`--ring: 152 76% 25%`, `5.85:1`), Passo 9 E2E em `.dark` e claro (`4 passed`, `14/14 WCAG 2.2 AA: sem achados`, capturas em Gist `6cef0d5c451c7050df6fa80aa2489468`) e Briefing `auth`/`rbac` (`#405`–`#408`), SemVer `0.10.1 -> 0.11.0`. PR `#404` já havia aterrissado em `github/dev@42c38bf52` com workflows manuais de deploy por ambiente (`ADR-0003`) e validadores `check_deploy_workflows.py`.
- Próximo candidato 80/20 mapeado: endpoint HTTP para `HitlReceiptAdapter` (`BF-03`), seletor de tema em `/settings` (`BF-04`) ou UI de atribuição de papéis a membros da organização (`member:*`, item remanescente de RBAC).
- **[NV]** CI remoto do PR 119, ACR independente, staging real, Forgejo e produção; histórico preservado.


## Estado verificado — 2026-11-24 (ciclo 120; append-only)

- Recontagem via `find` (`feature/120-hitl-receipt-http-endpoint` sobre `github/dev@e47983874`): `specs/` `110` diretórios (`588` arquivos, `001`–`120`), `.specify/assessments/` `108` (`458`), `.specify/validations/` `106` (`125`), `.specify/releases/` `106` (`106`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- Ciclo 120 (`2000/3125`, **`BF-03 -> fechado`**): `Error::ServiceUnavailable` → `503` sanitizado (`flora-core/src/error.rs`), rota RBAC `POST /api/v1/hitl/receipts` (`flora-api/src/routes/{hitl.rs,mod.rs}`), `3` contratos DB (`flora-tests/src/contract/hitl.rs`), trava lockstep `hitl: 3` (`82 -> 85`), Briefing `auth/rbac/hitl` (`#411`–`#413`) e SemVer MINOR `0.11.0 -> 0.12.0`.
- Próximo candidato 80/20 mapeado: seletor interativo de tema escuro/claro em `/settings` (`BF-04`) + contraste `:root --destructive` em tema claro, ou UI de atribuição/revogação de papéis a membros (`BF-02` remanescente).
- **[NV]** CI remoto do PR 120, ACR independente, staging real, Forgejo e produção; histórico preservado.


## Estado verificado — 2026-11-24 (ciclo 121; append-only)

- Recontagem via `find` (`feature/121-settings-theme-selector` sobre `github/dev@2ff91e229`): `specs/` `111` diretórios (`593` arquivos, `001`–`121`), `.specify/assessments/` `109` (`463`), `.specify/validations/` `107` (`128`), `.specify/releases/` `107` (`107`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- Ciclo 121 (`1500/3125`, **`BF-04 -> fechado`**): seletor interativo de tema claro/escuro (`ThemeSelector.svelte`, `ThemeStore.svelte.ts`, `utils/theme.ts` `flora.theme`) em `/settings`, correção WCAG `:root --destructive: 0 84.2% 40%`, polimento `RoleManager.svelte`, Passo 9 E2E (`4 passed`, `14/14 WCAG 2.2 AA: sem achados`, capturas em Gist `62253fe7a30a00b665e8277ae7b719cf`), issues `#415`–`#418`, SemVer MINOR `0.12.0 -> 0.13.0`.
- Próximo candidato 80/20 mapeado: UI + endpoints de atribuição/revogação de papéis e listagem/convite de membros da organização (`BF-02` remanescente, `member:*` / `/api/v1/rbac/roles/{id}/assign`) ou avaliação final dos itens com bloqueio externo (`BF-05` RLS runtime / `BF-06` bootstrap expiry).
- **[NV]** CI remoto do PR 121, ACR independente, staging real, Forgejo e produção; histórico preservado.


## Estado verificado — 2026-11-24 (ciclo 122; append-only)

- Recontagem via `find` (`feature/122-org-members-rbac-management` sobre `github/dev@8f984adb7`): `specs/` `112` diretórios (`598` arquivos, `001`–`122`), `.specify/assessments/` `110` (`468`), `.specify/validations/` `108` (`131`), `.specify/releases/` `108` (`108`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- Ciclo 122 (**`BF-02 -> fechado`**, encerrando todos os itens acionáveis `BF-01`–`BF-04` do `backlog_de_fechamento`): `MembershipRepository::update_role`, `GET/POST /api/v1/roles/members`, hardening de `assign_role`/`revoke_role` (`403` auto-rebaixamento/auto-revogação), lockstep DB `rbac: 3 -> 5` (`85 -> 87`), `MemberStore.svelte.ts` (`5/5` TDD) + `MemberManager.svelte` em `/settings`, Passo 10 E2E (`4 passed (37.5s)`, `15/15` WCAG `sem achados`, Gist `2458075a6526da72fd23bd43cf9f2fda`), Briefing `auth`/`rbac` (`#420`–`#423`) e SemVer MINOR `0.13.0 -> 0.14.0`.
- `backlog_de_fechamento` acionável encerrado (`BF-01`–`BF-04` todos `fechado`); restam apenas bloqueios externos/operacionais (`BF-05` ativação de RLS runtime mediante autorização SE e `BF-06` expiração de `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` em `2026-11-29T23:59:59Z`).
- **[NV]** CI remoto do PR 122, ACR independente, staging real, Forgejo e produção; histórico preservado.

## Estado verificado — 2026-11-25 (política de deploy automático; append-only)

- Decisão SWE: push/merge em `dev` → staging (API + web) e push/merge em `main` → produção (API + web); `workflow_dispatch` permanece como backup manual. Base real da branch `feature/auto-deploy-on-merge`: `github/dev@75548f8dea` (o espelho `origin/dev@1910d1c7d5` está defasado; sincronização Forgejo→GitHub é responsabilidade do fluxo de mirror existente).
- Contrato determinístico: quatro workflows com `on.push.branches` único por ambiente, guard de `github.ref`, fail-closed de webhook e etapa de webhook condicionada a `github.event_name == 'push' || inputs.deploy`; validador `scripts/ci/check_deploy_workflows.py` atualizado com fixtures/mutações para push correto, cross-env, webhook reutilizado, `:latest`, `cancel-in-progress`, `continue-on-error` e fail-closed ausente.
- Nenhum required check, piso, ratchet ou tripwire enfraquecido; nenhum merge, deploy, ativação de auto-deploy no Coolify, mudança de proteção ou force-push executado nesta mudança.
- **[NV]** CI remoto do PR, execução real dos workflows, segredos/webhooks do Coolify e deploy em staging/produção; histórico preservado.

## Estado verificado — 2026-12-01 (ciclo 134; append-only)

- **`[EV]`** Fase 0g do RLS: os seis handlers de `/api/v1/files` passam a executar membership/workspace guards e operações de banco na `TenantTx`; upload estagia bytes fora da transação e persiste metadata/quota em transação curta. Commit de código `e882ec6b6f`; `files` 8/8; gate PASS 11/92.
- **`[NV]`** CI remoto, ACR, merge em `dev`, promoção `dev→main` e deploy.

## Estado verificado — 2026-12-01 (ciclo 135; append-only)

- Ciclo 135 (`135-password-generator`, `#462..#465`, `0.20.0 -> 0.21.0`): fecha `BF-PG-01` com gerador CSPRNG de senhas fortes no Bootstrap e em `/settings` (`MemberManager.svelte`) + provisionamento local atômico sob `TenantTx` em `POST /api/v1/roles/members` (`rbac: 6`, `93` contratos DB). **[NV]** CI remoto, ACR e produção.

## Estado verificado — 2026-12-01 (ciclo 136; append-only)

- Ciclo 136 (`136-rls-rbac-hitl`, `#467..#469`, `0.21.0 -> 0.22.0`): conclui Fase 0h do RLS em `rbac.rs` (9 handlers) e `hitl.rs` sob `TenantTx`, com `rbac: 6`, `hitl: 3` (`93 total`) e prova PG18 descartável verde. **[NV]** CI remoto, ACR e produção.

## Estado verificado — 2026-12-01 (ciclo 137; append-only)

- Ciclo 137 (`137-password-generator-qualification`, `#471..#472`, `0.22.0 -> 0.23.0`): qualificação SpecKit `assess` completa e hardening anti-lockout/WCAG/i18n no gerador de senhas fortes (`test:e2e` 4/4, 18/18 WCAG PASS). **[NV]** CI remoto, ACR e produção.

## Estado verificado — 2026-12-01 (ciclo 138 — fechamento Fase 0 RLS; append-only)

- Ciclo 138 (`138-rls-ws-org`, `#474..#475`, `0.23.0 -> 0.24.0`): conclui Fase 0 do `RLS-01` (`org.rs`, `websocket.rs`, `select_organization` em `TenantTx` + prova PG18 10 tabelas, `websocket: 9/9`, `auth: 25/25`, gate `93/93`). Restam apenas decisões Tier 4 / SWE. **[NV]** CI remoto, ACR e produção.

## Estado verificado — 2026-12-01 (ciclo 139; append-only)

- `[EV]` Ciclo 139 (`139-collaborative-workspace-tasks`) fecha `BF-TASK-01`: `GET /api/v1/tasks?workspace_id=` lista todas as tarefas ativas do workspace (com `assignee_name`, filtro `assignee_id` opcional); `/tasks` ganha seletor de status sem arraste (WCAG 2.2 SC 2.5.7), responsável, filtro e exclusão confirmada.
- `[EV]` Local: contratos `tasks 8/8`, `notifications 6/6`, `check_gate_integrity.py` 11 legs / 94 total, Vitest server 100 testes, Playwright Chromium 4 passed com 0 achados WCAG 2.2 AA. Evidência: `.specify/validations/139-collaborative-workspace-tasks/evidence.md`.
- `[EV]` Contagens por `find`: assessments=117, specs=124, validations=134, releases=120.
- `[NV]` CI remoto no head do PR, ACR independente e promoção `dev -> main`.
- Release proposta `0.24.0 -> 0.25.0` (documental; bump/tag ficam com o SWE).

## Estado verificado — 2026-12-02 (auditoria de completude; append-only)

**Escopo:** código, CI remoto, produção e gates locais no head `dev@7b975f2b9a`. Rust local `1.100.0` (pin do repo/CI: `1.98.1`); PostgreSQL `18.6`.

### Repositório e remoto

- `[EV]` `git status`: branch `dev`, único worktree, árvore limpa exceto `AGENTS.md` (esta auditoria); sem stash. `github/dev` e `origin/dev` em `7b975f2b9a`; `github/main` e `origin/main` em `dc72b38e` (PR #515, um merge de promoção à frente). Sem tags e sem releases publicadas.
- `[EV]` CI remoto de 2026-12-02: `frontend-build`, `rust-build`, `db-tests` e `dependency-review` SUCCESS em `dev@7b975f2b9a` (12:43Z) e em `main@dc72b38e` (13:09Z); deploy staging/produção e mirror Forgejo SUCCESS. Nenhum PR aberto.
- `[EV]` Produção: `scripts/deploy/check_endpoints.py` `ok=true`; `/`, `/config.js`, `/health`, `/health/ready`, `/metrics`, `/api/v1/bootstrap/status` e preflight CORS retornaram `200` com `apiBaseUrl` e origem CORS exatos.

### Gates executados

- `[EV]` `cargo fmt --all -- --check` 0; `cargo clippy --workspace --all-targets -- -D warnings` 0 erros (29 advisories de dependências não usadas, não fatais); `cargo test --workspace` 148 passed / 108 ignored (13 suites); `cargo deny check bans licenses sources` ok.
- `[EV]` `python3 scripts/ci/check_gate_integrity.py` PASS: 4 required checks e 12 legs DB / 107 contratos; `check_deploy_workflows.py` + `--self-test` PASS.
- `[EV]` Frontend: `bun run check` 0/0 (4920 arquivos); ESLint limpo; Prettier limpo no código-fonte; Vitest `server` 26 arquivos / 117 testes; `vite build` ok. O `bun run lint` completo falha localmente apenas por `playwright-report/index.html` (gerado e gitignored; ausente em checkout limpo).
- `[EV]` Contratos DB: 107/107 passed em banco PostgreSQL 18 novo (`flora_audit_20261202`, `--ignored --test-threads=1`). O banco local `flora` está com checksum antigo da migração `20240818000001` (`81da23…` aplicado vs `4eb5ef…` no arquivo) e falha `run_migrations`; precisa ser recriado, não é falha de código.
- `[NV]` E2E Playwright autenticado, ACR independente, IdP OIDC real, Valkey/Meilisearch em runtime e carga/OOM em 2 vCPU/4 GB não foram executados nesta auditoria.

### Progresso vs. este ROADMAP

| Trilha | Estado em 2026-12-02 | Base |
|---|---|---|
| Seed v0.1 (README) | 8/9 itens `[x]` + Infra `[~]` | ~94% do checklist |
| Fases 0–12 | 0–6 e 12 entregues; 7–11 ausentes/deferidas | 8/13 fases ≈ 62% |
| P0 (OBJETIVO) | funcionalmente completo; hardening residual | ~90–95% |
| P1 (consolidação) | RBAC/settings/tema e operabilidade básica; docs, import/export, digest/email e observabilidade real ausentes | ~25% |
| P2–P3 | adiado por decisão explícita | ~0% |

Percentuais são por itens declarados, não por esforço. O Seed está próximo do fechamento; a visão completa (P1+P2) não está.

### Lacunas para o Seed v0.1 "completo"

1. **Release real:** manifests em `0.1.0`, docs em `0.26.4`, nenhuma tag/release; `release.yml` exige lockstep dos 6 manifestos com `vX.Y.Z`.
2. **RLS:** habilitado sem policies ativas; isolamento é aplicacional (`WHERE organization_id`). Ativação é decisão SE (`BF-05`).
3. **Bootstrap wildcard:** expiração documentada em `2026-11-29` não é aplicada por código (`BF-06`); env não está setado no ambiente auditado.
4. **Rate limiting:** no router real é in-memory (`RateLimiterState::default`); o construtor Valkey existe mas não é wiring. Extração confia em `x-forwarded-for`/`x-real-ip` com fallback loopback.
5. **DMs:** fatia REST entregue (146/147), mas sem link na sidebar, realtime, não lidos, edição/exclusão ou anexos.
6. **Docs:** README ainda diz “11 legs / 89 contratos”; ROADMAP/OBJETIVO tinham cabeçalhos de 2026-11-17/16 e última entrada no ciclo 139; `FASE 12 (Svelte 5)` aparece como pendente no README.
7. **Observabilidade:** `/metrics` emite contadores agregados reais (método×classe, duração, pool, uptime; ciclo 163) e readiness checa apenas o DB; OTLP não está exportando.

### Fora do Seed (não bloqueia o marco)

- Fases 7–11: Documents, Email, Integrations, AI feature flags e Tauri (deferido por ADR-0002).
- Meilisearch com indexação/rebuild real; provider S3/RustFS; PGMQ; realtime multi-nó; OTLP.
- P1/P2 do OBJETIVO: notas markdown, permissões finas/compartilhamento, import/export, digest/email, integrações profundas, paridade Macro.


## Estado verificado — 2026-12-10 (ciclo 193: rate-limit topology/wiring; append-only)

- **`[EV]`** `RATE-01` implementado: `create_router` passa a usar
  `RateLimiterState::with_optional_valkey(app_state.valkey.clone(), …)`; Seed
  sem Valkey mantém a janela em memória por nó, e um perfil com Valkey
  compartilha contadores `ratelimit:*` entre réplicas. ADR-0009 registra a
  topologia.
- **`[EV]`** Correções: `EVAL` atômico (INCR+EXPIRE+reparo de TTL ausente)
  elimina o risco de bloqueio permanente; o fallback em memória ganha cap de
  4096 buckets com poda por janela de cada bucket.
- **`[EV]`** Provas locais no worktree `193-rate-limit-wiring`: `fmt` RC 0,
  `clippy --workspace --all-targets -D warnings` RC 0, `cargo test --workspace`
  RC 0 (flora-tests 40 passed/157 ignored), `cargo deny` ok; contrato
  `contract::ratelimit::db_` 3/3 contra Valkey 8 real (TTL em `(0,60]`, sem
  chaves residuais) e RC 101 sem `VALKEY_URL`; `check_gate_integrity.py` PASS
  (14 legs / 145), `check_deploy_workflows.py` + self-test PASS.
- **`[EV]`** CI: leg `ratelimit` no job `db-tests` com serviço
  `valkey/valkey:8-alpine`; `run_leg` falha fechado se `VALKEY_URL` faltar.
- **`[NV]`** CI remoto do PR, ACR independente, merge em `dev`, promoção
  `dev→main`, tag e deploy.

## Estado verificado — 2026-12-10B (ciclo 194: métrica de rate limit degradado; append-only)

- **`[EV]`** `/metrics` passa a expor `flora_ratelimit_valkey_fallbacks_total`
  (counter). O rate limiter incrementa o contador exatamente uma vez por evento
  de erro/timeout do Valkey, no mesmo ponto em que arma o cooldown de 5 s;
  requests que apenas pulam o Valkey durante o cooldown não incrementam.
  ADR-0009 ganhou emenda de 2026-12-10 e o advisory do ciclo 193 foi fechado.
- **`[EV]`** Prova local no worktree `194-ratelimit-metric`: `fmt` RC 0;
  `cargo test -p flora-api middleware::metrics` 7 passed; `rate_limit`
  26 passed; `clippy --workspace --all-targets -D warnings` RC 0;
  `cargo test --workspace` 201 passed / 158 ignored; `check_gate_integrity.py`
  PASS (14 legs / 145, inalterado).
- **`[NV]`** Scrape Prometheus real, CI remoto do PR, ACR, merge em `dev`,
  promoção `dev→main`, tag e deploy.

## Estado verificado — 2026-12-10C (ciclo 197: BF-06 wildcard expiry; append-only)

- **`[EV]`** ADR-0007 executado em código: `*` é rejeitado após 2026-11-29 na validação de config e no branch de login wildcard (`wildcard_active`); recuperação por e-mail exato preservada. Contratos de auth/bootstrap atualizados para o comportamento expirado, sem mudar pisos (15 legs / 156).
- **`[EV]`** Prova local no worktree `197-bf06`: unit `config::bootstrap` 11 passed; DB `contract::auth::db_password_login::` 10 passed e `contract::bootstrap::` 13 passed em PG18 fresco (`flora_197`); gate/clippy/workspace a registrar na evidência do PR.
- **`[NV]`** Remoção das envs em produção/staging (ação operacional do SWE), CI remoto do PR, ACR, merge, promoção e deploy.

## Estado verificado — 2026-12-10D (ciclo 198: CI repaginação Fase A; append-only)

- **`[EV]`** Fase A da instrução do INBOX de CI/CD entregue sem tocar proteção: `scripts/ci/check_ci_canaries.py` (required nunca gated por `changes`; advisory condicionais; nightly; cache só salva em `main`), namespaces de cache Rust por job (`flora-rust-build`/`flora-db-tests`/`flora-e2e-browser`) e baseline versionada em `.specify/validations/198-ci-fase-a/baseline.md` (`measure_ci_baseline.py`: 50 runs concluídos, 27 SHAs, p50 de parede somada 11,20 min).
- **DEFER (198-ci-fase-a):** o agregador único `if: always()` como único contexto required fica **DEFER** — exige canários verdes no CI remoto + janela do SWE para trocar a proteção (GitHub conta `skipped` como sucesso; ADR-0003). Gatilho: canários verdes + janela agendada pelo SWE. Até lá, os quatro required seguem sempre ativos.
- **`[NV]`** CI remoto do PR, ACR, merge, promoção, deploy e eventual troca de proteção.

## Estado verificado — 2026-12-10E (ciclo 199: endurance dos canários CI; append-only)

- **`[EV]`** Correção dos falsos-negativos F1 do `check_ci_canaries.py` (mutação-provos pelo ACR de #768): `needs:` multilinha, `continue-on-error` por expressão/caixa/comentário, `save-if:` exato de `main`, `paths:` de workflow, schedule só em comentário, `if:` de step em required e `needs:` de advisory removido — todos detectados pelo novo `--self-test` (8 mutações + árvore limpa PASS). Nenhuma mudança semântica de workflow/contexto/proteção.
- **`[NV]`** CI remoto do PR (step de canários em `rust-build`), ACR, merge e promoção.

## Estado verificado — 2026-12-12 (auditoria completa do operador; append-only)

- **`[EV]` Repositório (fetch + inspeção ao vivo):** checkout local `dev@492bed37e0`
  (PR #771, ciclo 199), **208 commits atrás** de `github/dev@3609a901a4` (PR #835)
  e 0 à frente; `github/main@13d9a8d4c3` (PR #836) contém o `dev` remoto
  (`main..dev = 0`). Versão workspace `0.39.0`; **0 tags/releases**.
- **`[EV]` Worktrees (5):** principal em `dev`; três antigos limpos e 537 commits
  atrás do remoto (`impl/flora-rp-hardening`, `impl/flora-tenant-rls`,
  `impl/flora-holdout` em `~/.cache/opencode-wt/`); um ativo
  (`feat/225-axe-login-error` @ `3609a901a4`, sujo: 1 e2e modificado + artefatos
  não versionados do ciclo 207 em `.specify/assessments/` e `specs/`).
- **`[EV]` Árvore suja local:** `AGENTS.md` modificado (sessão de auditoria) +
  2 untracked pré-existentes (`.specify/memory/INBOX-*-2026-12-*.md`).
  **PRs abertos: 0** (`gh pr list`).
- **`[EV]` CI/CD:** nos heads atuais, verdes em `dev` e `main` — Rust CI, CI
  frontend, deploys Coolify (staging/produção) e mirror Forgejo. As falhas
  recentes (06–12/dez) concentram-se nos workflows de **deploy** (ex.: step
  `Build and push linux/arm64 image` no run `48644540073` do head local);
  houve ainda 1 Rust CI de PR (11/dez, `c5d2000`) e 1 CI frontend em `main`
  (11/dez, `4d13806`). Nenhum required check vermelho nos heads atuais.
- **`[EV]` Produção:** `scripts/deploy/check_endpoints.py` → `ok=true`, probes
  `/`, `/config.js`, `/health`, `/health/ready`, `/metrics`,
  `/api/v1/bootstrap/status` e CORS em 200.
- **`[EV]` Gates locais neste checkout:** `check_gate_integrity.py` PASS
  (4 required, 15 legs/156 contratos), `check_deploy_workflows.py` +
  `--self-test` PASS, `cargo test --workspace` 208 passed / 169 ignored.
- **Progresso (mantém a auditoria de 02/dez nesta base):** Seed 8/9 `[x]` + 1 `[~]`
  (~94% dos itens declarados); fases 0–12: 8/13 (~62%); P0 ~90–95%, P1 ~25%,
  P2 ~0%. Os 208 commits remotos (ciclos 200–224) ainda não estão refletidos
  nos artefatos locais — recontagem exige atualizar o checkout.
- **`[NV]`** E2E autenticado em produção/staging, IdP OIDC real, carga/OOM
  2 vCPU/4 GB, exporter OTLP e estado dos worktrees antigos após esta data.

## Estado verificado — 2026-12-12 (rechecagem ao vivo ~23:14Z; append-only)

- **`[EV]`** `git fetch github dev main`: checkout local `dev@492bed37e0` está
  **439 commits atrás** de `github/dev@ab21396184`, 0 à frente; `github/main
  @d9522380c9` é ancestral de `github/dev` (`merge-base --is-ancestor` exit 0).
  Sem tags (`git tag -l` vazio) e sem releases (`gh release list` vazio);
  versão workspace local `0.39.0`. Esta nota sucede os números da auditoria
  de hoje mais cedo (208 atrás, `github/dev@3609a901a4`, 0 PRs, 5 worktrees).
- **`[EV]`** PRs abertos: **1** — `#856` `chore(release): promote dev to main
  (231 SECURITY DEFINER prep)`, `MERGEABLE`; na rechecagem, `frontend-build`
  SUCCESS e `rust-build`/deploys de staging `IN_PROGRESS` (estado transitório).
- **`[EV]`** CI/CD: em `main@d9522380c9` todos os runs recentes SUCCESS
  (Rust CI, CI frontend, deploys de produção API/web, mirror). Em
  `dev@ab21396184` nenhum run concluído com falha no recorte. Falhas recentes
  no histórico: Rust CI em `feat/231-secdef-prep` (22:25Z e 22:45Z, heads já
  superados), deploy produção API em `main@571e2ac1` (01:52Z) e CI/deploy-web
  em `main@4d138068` (11/dez).
- **`[EV]`** Worktrees: **4** — principal (sujo: `AGENTS.md`, `OBJETIVO.md`,
  `ROADMAP.md` modificados + 2 `INBOX-*-2026-12-*.md` não versionados) e três
  `impl/flora-*` limpos em `~/.cache/opencode-wt/`; sem stash.
- **`[EV]`** Produção: `FLORA_WEB_URL=https://flora.mdmv.qzz.io
  FLORA_API_URL=https://flora-api.mdmv.qzz.io python3
  scripts/deploy/check_endpoints.py` → `ok=true`, 7 probes HTTP 200 — mas
  produção roda o código remoto (`main`), não este checkout local.
- **`[EV]`** Gates locais nesta base: `check_gate_integrity.py` PASS
  (15 legs/156), `check_ci_path_policy.py` PASS,
  `check_ci_canaries.py --self-test` PASS, `check_deploy_workflows.py
  --self-test` PASS.
- **Progresso:** inalterado vs. auditoria de 02/dez — Seed ~94% dos itens
  declarados, fases 8/13 (~62%), P0 ~90–95%, P1 ~25%, P2 ~0% `[INF]` por
  contagem de itens; ciclos remotos 200–231 seguem não recontados aqui.
- **`[NV]`** Conteúdo dos ciclos remotos além dos subjects, contratos DB e
  E2E autenticado nesta base, IdP OIDC real e carga/OOM em 2 vCPU/4 GB.
- **Correção 2026-12-12 (cargo):** a reexecução fresca de
  `cargo test --workspace` nesta base concluiu **208 passed / 169 ignored
  (13 suites)** `[EV]` — confirma a cifra da auditoria de hoje mais cedo;
  os 169 ignored não rodam sem PG (não executados aqui).

## Estado verificado — 2026-12-13 (base consolidada `a826f7c`; append-only)

- **`[EV]`** Checkout local `dev@a826f7c34a` **sincronizado** com `github/dev`;
  `github/main@4730f5ac3f` (PR #856 mergeado pelo SWE em 2026-12-12T23:34:40Z;
  PR #857 de consolidação mergeado em `dev` às 2026-12-13T00:05:40Z). Árvore
  limpa; **0 PRs abertos**; sem tags/releases; versão workspace `0.39.0`.
  Worktrees: 4 (principal limpa; 3 `impl/flora-*` limpas e preservadas).
- **`[EV]`** Contagens nesta base: specs **194** (máx. `213-secdef-prep`),
  assessments 184, validations 228, releases 204, bugs 13, ADRs 9, migrações
  **24**; pisos DB **15 legs / 167** contratos (`FLOORS` em
  `check_gate_integrity.py`).
- **`[EV]`** CI: `dev@a826f7c` e `main@4730f5ac` com todos os runs recentes
  SUCCESS (Rust CI, CI frontend, deploys staging/produção, mirror). Produção:
  `check_endpoints.py` `ok=true` (7 probes 200), reexecutado em 2026-12-13.
- **Escopo entregue nas specs 190–213 (já nesta base):** export de workspace,
  ciclo de vida de senha (troca forçada/voluntária, revogação de sessões na
  rotação, mapa de sessão expirada, página `/change-password`), eventos de
  auditoria de auth, importação de tarefas (CSV/atribuição), endurecimento
  DM (paginação `before`, races catch-up/load-older), harness de carga fail-
  closed (spec 210), fiação IdP→tenant (spec 209 + hardening 211) e
  preparação SECURITY DEFINER (spec 213).
- **Progresso:** mantida a leitura de 02/dez `[INF]` por itens — Seed ~94%,
  fases 8/13 (~62%), P0 ~90–95%; P1 avançou parcialmente (import/export de
  tarefas/workspace entregue) sem recontagem fina item a item `[NV]`.
- **`[NV]`** Execução real de carga/OOM em host Seed-class, IdP externo real,
  contratos DB/E2E reexecutados localmente nesta base (verde remoto via CI
  nos heads, `[EV gh]`), e estado do Forgejo além do mirror.
- **Correção 2026-12-13 (contratos DB):** ver
  `.specify/validations/214-db-contracts-rerun/evidence.md` — 167/167
  reexecutados localmente (15/15 legs nos pisos); metade DB do item (4)
  fechada, metade E2E autenticado segue `[NV]`.
- **Correção 2026-12-13 (quota concorrente, spec 216):** serialização por
  advisory locks provada sob uploads HTTP simultâneos (contrato novo, leg
  `files` 10/10, oráculo 169) — ver `.specify/validations/216-quota-concurrency-proof/evidence.md`.
  Resíduos restantes do item (5): purge↔DB, replay WS, hub multi-nó.

## Estado verificado — 2026-12-13 (pós-214/215/216; append-only)

- **`[EV]`** `dev@770e74e450` sincronizado (PRs #866/#873/#875/#881 mergeados
  nesta sessão de auditorias); `main@4730f5ac3f` (PR #856) ainda não contém as
  specs 214–216. Limpo, 0 PRs abertos, 0 tags/releases, `0.39.0`. Contagens:
  specs 197 (máx. 216), assessments 187, validations 233, releases 207, bugs
  13, migrações 25, pisos 15/**169**.
- **`[EV]`** Produção `ok=true` (7 probes 200). CI de `dev@770e74e`: frontend +
  mirror SUCCESS na leitura; Rust CI e deploys de staging em andamento.
- **Progresso mantido `[INF]`:** Seed ~94% dos itens, fases 8/13 (~62%),
  P0 ~90–95%, P1 ~25–30% (import/export parcial entregue), P2 ~0%. O código
  do item (1) da checklist (RLS runtime) e a metade build da 215 estão
  entregues; o restante é operacional/verificação (flip B2, IdP real,
  carga/OOM, tag B6, higiene B5, agregador B3) mais os resíduos de robustez
  do item (5) — lista completa no `OBJETIVO.md` pós-214.

## Estado verificado — 2026-12-13 (pós-214–221, promoção #903; append-only)

- **`[EV]`** `dev@e3448bc119` limpo e sincronizado; `main@5ae02468a3` (promoção
  #903 mergeada pelo SWE em 2026-12-13T13:54:53Z, após reconciliação #902).
  **0 PRs abertos, 0 tags/releases**, versão workspace `0.40.0`. Contagens:
  specs 201 (máx. `221-bootstrap-force-safety`), assessments 191,
  validations 238, releases 211, bugs 14, ADRs 9, migrações **26**, pisos DB
  15/**170** (oráculo reexecutado hoje PASS).
- **`[EV]`** CI: runs recentes de `dev` e `main` todos SUCCESS (Rust CI,
  frontend, deploys staging+produção, mirror). Primeiro **Release Prep
  real** na `main` SUCCESS (run 49118137349): `suggested-version=0.40.0`,
  check SKIPPED (bootstrap), artefato com changelog draft — spec 218 operando.
  Produção `check_endpoints.py` `ok=true` (7×200) em reexecução hoje; uma
  leitura anterior mostrou zeros transitórios em `web_root`/`web_config`
  com retry limpo em seguida (registrado como transiente observado, causa `[NV]`).
  Worktrees: 4 (principal limpa; 3 `impl/flora-*` preservadas); remoto com
  5 heads na auditoria (`dev`, `main`, `chore/160-evidence-screenshot`,
  `revert-755-dev`, `visual/154-157`) — refs locais de tracking obsoletas
  (~84) foram podadas com `git fetch --prune` (correção pós-ACR).
- **Specs 217, 218, 220 e 221 entregues nesta sessão** (219 foi o ciclo de
  reconciliação/validação, sem pasta de spec): gerador de carga via Actions
  (217, #894), bump `0.40.0` (Q3, #895), release-prep automático pós-merge
  (218, #901), remoção da superfície pool-direct morta de sessões (220, #908)
  e bootstrap FORCE-safe via secdef com probe 11→14 (221, #915).
- **Progresso mantido por itens declarados `[INF]`:** Seed ~94–96% (dois
  resíduos de código fechados nesta sessão — pool-direct de sessões e
  bootstrap — sem recontagem fina item a item `[NV]`); fases 8/13 (~62%);
  P0 ~90–95%; P1 ~25–30%; P2 ~0% (adiado por decisão). O restante do SEED
  é majoritariamente operacional (tag, flip, IdP, carga real, NC-3/B5/B3)
  mais purge↔DB, replay WS e hub multi-nó — lista vigente no `OBJETIVO.md`.

## Estado verificado — 2026-12-13 noite (pós-#933, tag e fix SBOM; append-only)

- **`[EV]`** `main@abf7899487` (promoção #933 do lote 220–224 mergeada
  pelo SWE às 21:06:51Z); `dev@bcc88dd777` sincronizado (contém a
  reconciliação #932). Produção `ok=true` (7 probes 200) reexecutado após
  os deploys. Specs **204**, migrações 26, pisos 15/**170**.
- **`[EV]`** Release Prep executou na promoção (run 49163902158, SUCCESS):
  `suggested=0.40.0`, `check=SKIPPED` (bootstrap), artefato conferido.
- **`[EV]`** Tag `v0.40.0` criada+empurrada sob autorização do SWE; o
  `release.yml` **falhou no primeiro run real** (49166300434): o
  `cargo-cyclonedx@0.5.10` pinado rejeita `--describe` com
  `--override-filename`. Nenhum draft/release foi criado; a tag foi
  removida remotamente. Fix (SBOM do crate publicado `flora-api`) em
  revisão no PR #934 — recriar a tag após a promoção do fix.
- **Progresso `[INF]`:** código do SEED completo (resíduos purge/replay/
  hub fechados e promovidos); restam só atos operacionais — tag (após o
  fix), flip, IdP real, carga real, NC-3/B5/B3. Sem recontagem fina `[NV]`.

## Estado verificado — 2026-12-14 (spec 225 landing host-split; append-only)

- **`[EV]`** Spec **225** mergeada em `dev` pelo PR #941 (merge `567d4b8d3a`,
  head `7b4a8538d5`): mesmo build decide a raiz por host — landing pública em
  `flora.mdmv.com.br`, raiz dos hosts internos `*.mdmv.qzz.io` em 302 para
  `/login`, CTAs "Entrar" absolutos só no host público. Tríade completa: CI
  remoto verde no head exato (obrigatórios + `e2e-browser` advisory PASS),
  roteiro executado com capturas antes/depois versionadas, ACR independente
  CORRECT em 3 rodadas (r1: SPA/trailing-dot/HEAD/teste-do-hook corrigidos;
  r2: `location.replace`; micro: CONFIRMED).
- **`[EV]`** Specs **205**, migrações 26, pisos 15/**170** (oráculo PASS).
- **Pendente, ato do SWE:** promoção `dev→main` da 225 (PR preparado e
  escalado neste ciclo) e, após deploy, DNS `flora.mdmv.com.br` → host +
  segundo domínio no app Flora Web (runbook §4; NC-1 do assess). Até lá o
  nome público não resolve e só o redirect interno vale.
- **Progresso `[INF]`:** inalterado em termos de fase — foi um incremento de
  superfície (divulgação × login), não um item do backlog operacional.

## Estado verificado — 2026-12-14 tarde (fix load harness; append-only)

- **`[EV]`** Bug do harness de carga corrigido em revisão neste ciclo
  (`.specify/bugs/load-harness-vu-sizing/`): `preAllocatedVUs` agora nasce no
  cap `MAX_VUS` do operador — `dropped_iterations=0` em 3/3 runs positivos
  (o run 49282216411 falhava só por 1 drop no 1º segundo); controle negativo
  com cap faminto falha com 133 drops (guarda A3 íntegra, thresholds intactos).
- **`[EV]`** Resíduo novo de servidor no staging: p95 oscilou 200ms → 418ms →
  983ms nos mesmos parâmetros conservadores (5/s), com falhas de
  `/health/ready` sob carga e latência mínima subindo (~128ms → ~182ms).
  Causa `[INF]` contenção no host; diagnóstico completo é do SWE.
- **Progresso `[INF]`:** item 3 do checklist (carga) segue `[NV]` para
  validação — faltam a atestação de caps (`docker stats`) do SWE e um host
  estável; o harness agora mede o servidor, não o próprio arranque.

## Estado verificado — 2026-12-14 noite (preflight de token; append-only)

- **`[EV]`** Harness de carga ganha preflight de token (bug
  `load-token-preflight`, em revisão neste ciclo): wrapper recusa com exit 2
  antes do k6 quando o token org-scoped está inválido/expirado — provado
  local (stub) e por dispatch negativo/positivo (runs 49349486644 /
  49349638536; checks 302/302 e dropped=0 no positivo, falha só no p95=508ms
  do servidor de staging).
- **`[EV]`** Promoção #950 (spec 226) mergeada pelo SWE às 17:32:51Z
  (`be7afdc3e`); reconciliação pós-950 segue neste ciclo.
- **`[EV]`** INBOX à Autonoma (#495 no Forgejo) **mergeado com disposição
  `blocked_tier4`**: a constituição dela também proíbe deploy/mutação em
  produção — itens 1–5 não executados por ela (item 1 já se resolveu pela
  fila, raiz 302 desde 16:56Z); itens 2–6 voltam à fila humana/SWE. Nenhum
  token foi usado por ela para mutação.
- **Progresso `[INF]`:** inalterado; o gargalo do Seed segue operacional
  (flip, DNS, NC-3/B5, caps da carga) — agora explicitamente Tier-4 humano
  também na Autonoma.

## Estado verificado — 2026-12-14 ~18:45Z (auditoria de estado; append-only)

**Inventário ao vivo `[EV]`:** `main@401bc4c88da4` (SWE mergeou a promoção #953 às
18:42:41Z), `dev@249fdccf753a` limpo e sincronizado com `github/dev`; **0 PRs
abertos** no GitHub; topologia `main` à frente de `dev` por 1 commit (merge da
promoção #953) — reconciliação `main→dev` ainda pendente, padrão pós-promoção.
Worktrees `impl/*` (3) preservadas; branch local `docs/hitl-proof-20261214`
(base `c3f75d2f6`) e `chore/190-holdout-promotion`/`visual/154-157` não
reconhecidas como desta sessão — intocadas, sem evidência de posse para herdar.
Stash vazio. Release `v0.40.0` publicada (tag `32ed39283…` → commit
`1a9ec91b65`); release Prep do merge #953 rodou SUCCESS (draft, tag humano).
CI em `main` no head da promoção: `CI` e `Mirror` SUCCESS; `Rust CI` e os dois
deploys ainda `in_progress` no momento da auditoria `[EV]` (conclusão `[NV]`).

**Contagens `[EV]`:** specs **206**, migrações 26, assessments 195, validations
248, releases 215, bugs 19, ADRs 9, pisos 15/**170** (oráculo PASS no ciclo 226).

**Ambiente `[EV]`:** produção `https://flora-api.mdmv.qzz.io/health` 200 e
`https://flora.mdmv.qzz.io/` **302 → /login** (spec 225 efetiva desde 16:56Z);
staging `https://flora-staging-web.mdmv.qzz.io/` 302 → /login;
`flora.mdmv.com.br` **não resolve** (DNS/Coolify pendentes). Inventário
Coolify (16:20Z): 4 apps `running:healthy`, ainda Git-source; limites 4g/2
CPU aplicados via API.

**Progresso `[INF]` (leitura herdada, sem recontagem item a item):** Seed
~94–96% dos itens declarados; fases 0–12: **8/13 (~62%)**; P0 ~90–95%;
P1 ~25–30%; P2 ~0% (adiado por decisão). O percentual segue `[INF]` porque a
maior parte do que falta é ato operacional/Tier-4, não código pendente.

**Leitura consolidada do que falta para o Seed "total e definitivo" `[EV]`+
`[INF]`:** (1) flip RLS (código pronto em 214/220/221; envs `flora_app` +
`MIGRATION_URL` e script de papéis nos bancos reset — ato humano no Coolify);
(2) IdP real Zitadel (fiação 209/211 pronta, credenciais não depositadas —
`[NV]`); (3) carga/OOM em 2vCPU/4GB `[NV]` — harness corrigido (VU + preflight
de token), faltam caps atestados por `docker stats` e host estável (p95
oscilou 200→983ms em staging); (4) NC-3 pull-only GHCR nos 4 apps (ato humano,
pull de prova primeiro); (5) B5 remover `FLORA_BOOTSTRAP__ADMIN_*` do Flora Web
produção; (6) DNS/domínio `flora.mdmv.com.br`; (7) agregador único `if:
always()` (B3) pós-flip/canário verde. Os itens 1–6 também foram delegados à
Autonoma via INBOX PR #495 (Forgejo), que os dispositionou como
`blocked_tier4` — constituição dela também proíbe deploy/mutação em produção;
a fila é humana/SWE, confirmado por ela sem uso de valores de token.

## Estado verificado — 2026-12-14 ~19:40Z (janela operacional Seed; append-only)

- **`[EV]`** Sob autorização expressa do SWE, **B5 executado** (4 envs `FLORA_BOOTSTRAP__ADMIN_*` removidas do Flora Web produção; verificado zero restantes) e **DNS/domínio executado** (`flora.mdmv.com.br` A proxied na zona `mdmv.com.br`, resolvendo; segundo domínio adicionado no app via campo `domains`; `https://flora.mdmv.com.br/` 200 com a landing e CTAs absolutos; `https://flora.mdmv.qzz.io/` 302 → `/login`). Detalhe em `.specify/validations/237-seed-ops-window/evidence.md`.
- **`[EV]`** Bloqueio físico/credencial para os outros 5 atos: flip RLS (API do Coolify sem execute/query/console/command/exec — 404 em GET e POST; sem SSH/host no cofre; Docker local é outro host); NC-3 (pull GHCR `denied` até com token local; sem acesso ao host para validar credencial); IdP (nenhum dotfile/secret Zitadel/OIDC); carga `[EV]` (sem `/stats`; p95 instável); B3 (pré-condição pós-flip não satisfeita). **Não é falta de autorização** — é alcance de rede/credencial.
- **Checklist SEED — delta:** item 5 (B5) e item 8 (DNS/domínio) **fechados**; itens 1–4, 6–7 seguem pendentes com comandos exatos no evidence. Verificação pós-janela: health 200, ambos os hosts estáveis.

> **Correção append-only (2026-12-14 ~20:00Z, ACR PR #957):** a linha acima
> chamou "item 8 (DNS/domínio)" ao registrar a leitura consolidada de 7 itens
> (onde DNS = item 6 e B3 = item 7). No inventário completo do `OBJETIVO.md`
> (8 itens), DNS/domínio é o item 8 e B5/NC-3/B3 o item 7 — esta é a numeração
> canônica; o estado factual (B5 + DNS fechados, cinco atos abertos) permanece.

## Estado verificado — 2026-12-14 ~21:00Z (flip RLS; append-only)

- **`[EV]`** Item 1 do checklist Seed **FECHADO**: script de papéis executado pelo SWE nos bancos reset de staging e produção; envs `DATABASE_URL`→`flora_app` + `FLORA_DATABASE__MIGRATION_URL` aplicadas nas duas APIs via API do Coolify; deploys oficiais SUCCESS (runs 49387825367 / 49388493296); `/health/ready` 200; canary autenticado verde nos dois ambientes (login, org, select-org rotacionando, workspaces/tasks/channels/files 200). Detalhe: `.specify/validations/239-rls-flip/evidence.md`.
- **`[EV]`** B5 e DNS/domínio (itens do checklist) seguem fechados desde 19:4xZ; NC-3 não é configurável pela API do Coolify (`build_pack` de imagem e campos de registry rejeitados — painel do operador); IdP sem credencial no cofre; carga `[EV]` sem `docker stats`.

## Estado verificado — 2026-12-14 ~21:10Z (auditoria pós-flip; append-only)

**Inventário ao vivo `[EV]`:** `dev@8cfa52a6f66e` limpo e sincronizado com `github/dev`; `main@f69325656a1c` (última promoção mergeada #959); único PR aberto é **#962 (dev→main)** em estado **UNSTABLE** — todos os required checks PASS no head `8cfa52a6f66e`, um job **advisory** `build-and-push` falhou por `curl: (28) timeout` no webhook de staging (run 49391910754; fila do Coolify ocupada), não re-disparado para não duplicar deploy. Worktrees `impl/*` (3) preservadas; branches locais `docs/hitl-proof-20261214`, `chore/190-holdout-promotion`, `visual/154-157` não reconhecidas como desta sessão — intocadas. Stash vazio. Release `v0.40.0` publicada, tag imutável habilitada.

**Contagens `[EV]`:** specs 206, migrações 26, assessments 195, validations 253, releases 215, bugs 19, ADRs 9, pisos 15/**170** (oráculo PASS).

**Checklist Seed — 3 de 7 atos fechados `[EV]`:** (1) **flip RLS** nos dois ambientes com canary autenticado verde (`.specify/validations/239-rls-flip/`); (5/8) **B5** (envs de bootstrap removidas) e **DNS/domínio** (`flora.mdmv.com.br` 200, `flora.mdmv.qzz.io` 302 → `/login`). Restam quatro: **NC-3** (API do Coolify rejeita build_pack de imagem/campos de registry — só painel, após validar pull no host), **Zitadel** (nenhum dotfile/secret OIDC no cofre), **carga `[EV]`** (sem `docker stats`/host estável; p95 oscilou 200→983ms), **B3** (pré-condição flip+canário agora satisfeita; falta PR do agregador `if: always()` + janela de troca do required via `FLORA_BRANCH_PROTECTION_TOKEN`).

**Ambiente `[EV]`:** `https://flora.mdmv.com.br/` 200 com landing/CTA absoluto; `https://flora.mdmv.qzz.io/` e staging 302 → `/login`; API health `{"status":"ok","search":false,"messaging":false}`; 4 apps Coolify `running:healthy`, limites 4g/2 CPU, ainda Git-source.

**Progresso `[INF]` (inalterado, sem recontagem item a item):** Seed ~94–96%, fases 8/13 (~62%), P0 ~90–95%, P1 ~25–30%, P2 ~0%. Os atos abertos são operacionais/humanos, não código pendente.

> **Correção append-only (2026-12-14 ~21:30Z, ACR PR #963 r1):** o título
> "(5/8) B5 e DNS" desta seção mistura enumerações: "3 de 7" conta **atos
> operacionais** (flip, B5, DNS, NC-3, IdP, carga, B3); no checklist canônico
> de 8 itens do `OBJETIVO.md`, B5 mora no **item 7** e DNS no **item 8**. Os
> fatos são os mesmos nos dois documentos; só os rótulos estavam trocados.
## Estado verificado — 2026-12-14 ~22:00Z (B3 código; append-only)

- **`[EV]`** Spec 227 (agregadores CI) implementada em revisão: `ci-gate`/`rust-gate` com `if: always()`, oráculo e canários pinando needs+shell dos agregadores (mutações detectadas), workflow de troca de proteção dry-run por default com payload PUT reconstruído e tipado (provado localmente com `gh` fake). Pré-condição do B3 (flip+canário) satisfeita; **a troca dos contextos required em si é a janela seguinte**, separada do merge do código.

## Estado verificado — 2026-12-14 ~22:55Z (janela B3; append-only)

- **`[EV]`** B3 **FECHADO**: contextos required de dev/main trocados para `[ci-gate, rust-gate]` via workflow `branch-protection-switch.yml` (dry-run 49413201936 → apply 49413351299 SUCCESS), verificação independente pela auditoria `--remote` (run 49413432067: `live required contexts match` nos dois branches). Evidência: `.specify/validations/241-b3-window/evidence.md`.
- **Resta do Seed:** NC-3 (painel Coolify), IdP Zitadel (sem credencial no cofre — reverificado por nomes), carga `[EV]` (sem `docker stats`/host estável, p95 oscilante). Nenhum dos três é código pendente.

## Estado verificado — 2026-12-15 (auditoria do operador; append-only)

- **`[EV]` Âncora:** `dev@e1771635b` = `github/dev` (sujo só por `AGENTS.md`/`Cargo.lock` pré-existentes); `main@7c8f3e9da` pós-#967, **não-ancestral** de `dev` pelo merge — reconciliar `main→dev` antes da próxima promoção. **0 PRs abertos**; release `v0.40.0` (2026-12-13) é a única tag. Worktrees `impl/*` (3, limpas, ~1291 commits atrás, 1–3 únicos cada) preservadas.
- **`[EV]` Gates hoje:** Rust CI + CI verdes em `dev` (49534911172/49534911176); produção verde em `main` (2026-12-14T23:32Z). Local: `cargo test --workspace` 222 passed / 0 failed / 181 ignored, oráculo PASS (15/170), Vitest server 176/176. DB legs locais `[NV]` (CI verde).
- **Quebrado, com causa:** deploy de **staging** (API e Web) falha no webhook com HTTP 404 — segredos `COOLIFY_*_DEPLOY_WEBHOOK` com UUIDs antigos (apps recriados). Diagnóstico NC-3 mergeado (#968): apps já pull-only (`dockerimage`, tags corretas); falta rotacionar segredos + deploy de painel como prova. Staging no ar responde 200/`config.js` correto às 13:01Z, mas **não recebe deploy novo** enquanto o webhook estiver 404.
- **Progresso `[INF]` (inalterado):** Seed ~94–96% (4/7 atos operacionais: flip RLS, B5, DNS, B3), fases 8/13 (~62%), P0 ~90–95%, P1 ~25–30%, P2 ~0%. Restam 3 atos do Seed, todos operacionais: NC-3 (webhooks + painel), IdP Zitadel Cloud FREE provisionado com callback `[EV]` (ADR-0008 emendado, #969), carga `[EV]` em host estável. Nenhum é código pendente.

## Estado verificado — 2026-12-16 (auditoria de estado; append-only)

- **`[EV]` Âncora:** `dev@da5eca9a6` = `github/dev`; `github/main@9a3e722ef` (promoção #979) agora **ancestral** de `dev` (#989 reconciliou). **0 PRs abertos**; `v0.40.0` única tag; 3 worktrees `impl/*` preservadas. Sujo: `AGENTS.md`, `Cargo.lock` (sqlx 0.9.1), `OBJETIVO.md`/`ROADMAP.md` (apêndices de 2026-12-15) e 1 assessment untracked.
- **`[EV]` Gates hoje:** Rust CI/CI/Mirror verdes no head de `dev` (49884013511/49884013508/49884013509); oráculo local PASS (15 legs / **172** pisos). Deploys: os **quatro** workflows Coolify falham no webhook (exit 22; 404 dos UUIDs antigos) desde a recriação dos apps; imagens publicam OK; update de container só por **Redeploy no painel**. Runtime saudável: landing 200, web `/login` 200, API prod live/ready 200, staging API live 200.
- **Progresso `[INF]` (inalterado):** Seed ~94–96% (4/7 atos operacionais fechados: flip RLS, B5, DNS, B3), fases 8/13 (~62%), P0 ~90–95%, P1 ~25–30%, P2 ~0%. Restam 3 atos operacionais do Seed (webhooks, IdP Zitadel, carga `[EV]`) e resíduos de produto (DM edição/exclusão/anexos, convite/e-mail, OTLP, multi-réplica) fora dos atos.

## Estado verificado — 2026-12-21 (auditoria de estado; append-only)
- **`[EV]` Inventário vivo:** `dev@71604332d` = `github/dev`; `github/main@9a3e722ef` segue **ancestral** de `dev` (25 commits em `dev` ainda não promovidos). **0 PRs abertos**; release **v0.40.0** (2026-12-13) segue a única tag. Worktrees: principal + `feature/229-factory-jobs-screen` (limpa, 1 commit de docs à frente de `dev`); branches antigas `impl/*` (2026-12-06) e `visual/154-157` preservadas. Sujo: `AGENTS.md` e `Cargo.lock` (pré-existentes).
- **`[EV]` Gates locais hoje:** `cargo fmt --all -- --check` limpo; oráculo `check_gate_integrity.py` PASS (15 legs / **172** pisos); `cargo test --workspace` **232 passed / 0 failed / 183 ignored** (DB-gated); Vitest server **176/176**. CI agendada verde no head de `dev` em 2026-12-21 (Rust CI, CI, Branch Protection Audit); DB legs locais `[NV]` (cobertos por CI verde).
- **`[EV]` Runtime ao vivo (2026-12-21):** API prod health/live e ready 200; landing `flora.mdmv.com.br` 200; web prod `/login` 200; API staging live/ready 200; web staging `/login` 200. Deploys Coolify: os últimos runs (2026-12-16/17) falharam no disparo do webhook (UUIDs antigos), sem run novo desde então; imagens publicam OK e containers seguem atualizando por **Redeploy no painel**.
- **Rechecagem pontual:** edição, exclusão e anexo de DM existem na API (`dms.rs`) e na UI (`dms/+page.svelte`); prova de runtime em produção `[NV]`.
- **Progresso `[INF]` (inalterado):** Seed ~94–96%, fases 8/13 (~62%), P0 ~90–95%, P1 ~25–30%, P2 ~0%. Restam 3 atos operacionais (webhooks, IdP Zitadel provisionado, carga `[EV]` em host estável) e resíduos de produto (convite/e-mail transacional, exporter OTLP, prova multi-réplica).


## Estado verificado — 2026-12-28 (ciclo de continuação; promoção dev→main)

- `[EV]` `dev@bf2d8f2ac`: PRs #992 (deps/segurança/imagem), #993 (docs/estado) e #994 (feature 229 tela de jobs da fábrica) mergeados com required checks verdes nos heads exatos; worktrees herdadas (deps, docs, 229) drenadas; 0 PRs de dev abertos antes desta promoção.
- `[EV]` Gates: `npm audit` 0; Vitest server 38/201 (201 testes); client MediaPreview 1/1; E2E+axe 1 passed/4 auditorias sem achados; `cargo check --locked`; `cargo vet` 430 exempted; Docker `deps-v2` HTTP 200; scripts CI PASS.
- `[NV]` Promoção `dev → main` (PR próprio após o merge do kit documental em dev) e deploy são humano/SWE-gated; hub `factory-jobs/1` real e observação pós-deploy permanecem `[NV]` até ação do SWE/operador.

## Estado verificado — 2026-12-28 (spec 230: permissão granular `factory:read`)

- `[EV]` Follow-up NC-3 da spec 229 entregue em branch própria: `factory:read` granular em Rust/DB/seed/TS/UI/proxy com backfill idempotente do Admin builtin; `org:admin` isolado deixa de acessar `/factory` e `/api/factory-jobs`.
- `[EV]` Testes locais: Rust workspace + clippy/fmt, DB contract RBAC 7/7, migração local idempotente, Vitest server 203/203, svelte-check/build, Playwright 2 cenários + 2 capturas 1400×900, scripts CI e `cargo deny` verdes.
- `[NV]` CI/ACR no head do PR; PR #996 `dev → main` e deploy continuam pendentes de ação do SWE (Tier 4). PostgreSQL local 18.3 vs recomendação ≥18.7 em produção segue como follow-up operacional.

## Estado verificado — 2026-12-28 (deps de segurança Rust)

- `[EV]` Bump de patch `rustls-webpki` 0.103.17 e `cookie` 0.18.4 para corrigir RUSTSEC-2026-0382 e RUSTSEC-2026-0594; lock e isenções cargo-vet em sync; check/clippy/test/vet/deny/scripts locais PASS.
- `[NV]` CI/ACR remotos e follow-ups operacionais (PostgreSQL ≥18.7 em produção, Node 22.24/base image, demais crates) seguem pendentes.

## Estado verificado — 2026-12-28 (bug tasks-page-layout)

- `[EV]` Layout da página `/tasks` corrigido em branch própria: criação compacta acima do quadro, quadro em largura total e 3 colunas Kanban visíveis em 1400×900 sem scroll horizontal, com scroll interno em 900×700; testes E2E/axe/capturas reais antes/depois e evidência local.
- `[NV]` CI/ACR remotos e observação pós-deploy; promoção #996 e webhooks Coolify continuam pendência Tier 4/SE.

## Estado verificado — 2026-12-28 (spec 231 setup wizard primeira inicialização)

- `[EV]` Primeira inicialização ganhou tela própria `/setup` com descoberta read-only (`GET /api/v1/bootstrap/discovery`, 200 só enquanto vazio, 410 depois, `no-store`, sem segredos) e 10 checks honestos (inclui e-mail/SMTP/CPaaS indisponível no Seed 0.1); redirects de `/login` e `/` para `/setup`; validação local completa + mídia/screenshots; evidência em `.specify/validations/231-setup-wizard-first-run/`.
- `[NV]` CI/ACR remotos no head do PR, merge em `dev` e promoção `#996 dev→main`/deploy (Tier 4 SWE) seguem não observados; MX/SPF/DKIM/DMARC, presets/teste SMTP e token de bootstrap fora-de-banda ficam DEFER com gatilhos no decision.

## Estado verificado — 2026-12-29 (bug e2e-import-json-assignee)

- `[EV]` Estabilizado o e2e `workspace-import-json.e2e.ts` sob o limiter mono-IP: helper de espera/reload aplicado após o toast nos 3 cenários, sem afrouxar asserções nem tocar produto; causa raiz provada pelo artefato Playwright do CI (429 no refresh pós-import, quadro stale).
- `[NV]` CI remoto/ACR/merge em `dev` e re-observação do `e2e-browser` na promoção `#996` (`dev → main`, Tier 4 SWE) ficam para o PR deste ciclo.
