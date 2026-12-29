# OBJETIVO — Flora

**Data da consolidação:** 2026-11-16 (atualizado no ciclo 033)  
**Escopo:** repositório `flora` (workspace Rust modular monolith + `apps/frontend` Svelte 5).  
**Fontes:** inspeção do código/artefatos locais, `.specify/memory/constitution.md`, `specs/001-033`, `.specify/assessments/003-033`, verificações locais executadas em 2026-11-15, e pesquisa consolidada em `docs/research/2026-11-15-flora-seed-80-20-research.md` e `docs/research/2026-11-15-macro-alternative-80-20-research.md`.

## 1) Norte estratégico (o que a Flora quer ser)

Construir uma **alternativa viável, performática e self-hosted ao [Macro](https://github.com/macro-inc/macro)** para **pequenas e médias empresas (PMEs)**, operável em **VPS barata** (com limites realistas), como suíte colaborativa open-source (**AGPL-3.0**) em **Rust + PostgreSQL**, com UI em **Svelte 5** (e empacotamento **Tauri** para desktop/mobile em fases posteriores).

Princípios diretores:
- **Debloat:** remover/substituir dependências proprietárias e pesadas; evitar replicar a complexidade operacional do Macro “as-is”.
- **Postgres-first / componentes opcionais:** núcleo simples (monólito modular), adicionando Valkey/Meilisearch/RustFS/OIDC avançado etc. apenas por perfil/necessidade comprovada.
- **Fatias verticais verificáveis:** entregar fluxos núcleo utilizáveis com evidência antes de ampliar escopo.
- **VPS test:** viabilidade prática em host modesto (alvo recomendado: ~2 vCPU / 4 GB RAM; perfis menores com tuning/limites).

> O Macro (AGPL) é referência de produto/escopo (email, chat, docs, tarefas, calls, agents/IA, CRM, databases, calendar, storage, PRs), mas sua implementação é ampla e pesada para VPS barata; a Flora busca o **subconjunto 80/20 de maior valor para PMEs** com operação enxuta.

## 2) MVP 80/20 (Seed “Macro-like” enxuto)

### P0 — Núcleo a tornar utilizável e seguro
- **Identidade/tenancy:** auth e contexto (usuário/org/workspace) consistentes, sessões/JWT confiáveis, RBAC básico e isolamento multi-tenant.
- **Comunicação:** workspaces/canais (e DMs básicos quando viável), mensagens persistidas e realtime mínimo confiável.
- **Execução:** tarefas leves (criar/listar/atualizar/status/atribuição básica) vinculadas ao contexto.
- **Arquivos básicos:** upload/download real, metadados/permissões mínimas, quotas coerentes, storage local por padrão.
- **Busca básica:** Postgres FTS integrada aos objetos núcleo; motores externos opcionais.
- **Notificações in-app mínimas:** eventos core gerando sinalização/consulta básica.
- **Operabilidade:** setup dev reprodutível (compose), migrações, health/readiness úteis, backup/restore documentado.

### P1 — Consolidação
- Notas/docs markdown leves (sem CRDT pesado), permissões/compartilhamento mais finos, import/export, digest/email opcional, observabilidade básica.

### P2 — Adiar (até Seed estável e demanda comprovada)
- Cliente de email/sync multi-conta completo, calls/gravação/transcrição, CRM e databases genéricas, canvas, agentes/IA com memória/rotinas/sandbox avançados, integrações profundas (calendar/PR/WhatsApp), paridade de UX/superfície do Macro.

## 3) Estado atual (consolidado em 2026-11-16)

### 3.1 Governança e artefatos
- Constituição v1.3.0; specs 001-009; assessments 003-009 (go nos ciclos executados). Bug flow SpecKit usado pontualmente. Documentação de direção em `OBJETIVO.md`, `ROADMAP.md` e `docs/research/`.

### 3.2 Implementação observada
- **Backend:** `flora-api` (Axum) como entrypoint real. `flora-core` concentra domínio/infra; crates de feature existem com implementação parcial/duplicação.
- **Capacidades presentes (heterogêneas):** health, auth/OIDC com PKCE e JWT/sessão, `POST /api/v1/auth/select-organization` (membership + rotação jti/sessão), rotas de org/workspace/canais/mensagens/tarefas/arquivos/busca/notificações, WebSocket com persistência/publicação parcial.
- **Frontend:** `apps/frontend` (Svelte 5) é o alvo canônico; `apps/web` legado/importado não-canônico. Ciclo 009 adiciona fatia mínima (callback `state`, select-org + rotação de token, guards, workspace→task via API).
- **Dev/infra:** `docker-compose.yml` (PostgreSQL 18/Valkey/Meilisearch, alinhado a `uuidv7()` nativo da migração inicial, ciclo 010), workflows CI Rust/frontend; CI Rust inclui job `db-tests` (Postgres) para testes DB-backed `select-organization` (ciclo 009).

### 3.3 Verificado localmente (evidência executada, 2026-11-15/16)
- Baseline Rust (recorrente): `cargo fmt --check`, `cargo check -p flora-api -p flora-core -p flora-tests`, `test -p flora-core --lib`, `test -p flora-tests --lib` verdes nos ciclos; DB-backed contracts via jobs/testes env-gated em Postgres 18 descartável quando aplicável.
- **Ciclo 010:** compose/docs reconciliados para PostgreSQL 18 (`uuidv7` nativo, sem editar migração aplicada); smoke integrado `docs/dev-smoke.md` **rc=0** em stack PG18 isolada (alt-port por conflito externo em 5432); checks frontend determinísticos ok. **PR #213 mergeado.**
- **Ciclo 011 (PR #214, CI 6/6 verde, mergeado):** contrato `POST /tasks` (description/assignee_id), `ApiError` tipado (401 com `lockSession()`), `setOrganization` limpa flags, guard `/tasks`, testes/docs. `dev@598f08152`.
- **Ciclo 012 (PR #215, CI 6/6 verde incl. `db-tests`, mergeado):** autoridade de sessão DB-backed (`jti`) nos extractors HTTP, preservação de corpo 401 no cliente, 7 casos DB de sessão. `dev@8028aa28e`.
- **Ciclo 013 (PR #216, CI 6/6 verde incl. `contract::messaging::db_`, mergeado):** fatia REST `workspace→canal→mensagem` (listar/criar canais por workspace, post/list mensagens com `thread_id`, path tenancy C19), wiring frontend mínimo com DTOs/IDs reais, ajuste `ChannelType` sqlx para schema VARCHAR; 3 testes DB-gated messaging (PG18 alt-port). `dev@530d63fea`.
- **Ciclo 014 (PR #217, CI 6/6 verde incl. `contract::websocket::db_`, mergeado):** autoridade de sessão DB-backed no handshake `/ws` (paridade HTTP via verificador compartilhado), alinhamento de path/transporte (`/api/v1/ws`, Bearer/`?token=`) e envelopes mínimos no cliente com hardening de ciclo de vida/reconnect; 8 testes DB-gated websocket + regressões auth/messaging. `dev@f59122aa8`.
- **Ciclo 015 (PR #218, CI 6/6 verde incl. `db_message_catch_up_after_cursor`, mergeado):** realtime mínimo/catch-up para mensagens persistidas (slice A) — cursor `after` determinístico (ASC, `(created_at,id)`), hub in-process + eventos canônicos pós-commit (REST/WS), assinaturas/fanout WS com isolamento org/canal e convergência idempotente no frontend. `dev@ec0be14e0`.
- **Ciclo 016 (PR #219, CI 6/6 verde, mergeado):** hardening Seed/VPS (slice C) — pool DB config-driven e init único, `search`/`messaging` opcionais com degradação/config-gating, readiness DB-aware e hints de capacidade, compose com profiles/limites/healthchecks (`core`/`realtime`/`search`), alinhamento `FLORA_*`/docs e notas mínimas de backup/restore. `dev@0989fe00d`.
- **Ciclo 017 (PR #220, CI verde, mergeado):** arquivos binários seguros (slice B) — migração aditiva `files.workspace_id`, upload multipart em streaming e download em streaming (storage local contido, temp+rename atômico, checksum SHA-256, limites/validação MIME básica), endpoints/contrato FE-compatível e authz/tenant checks no caminho feliz. `dev@12f39f626`.
- **Ciclo 018 (PR #221, CI verde, mergeado):** hardening do slice de arquivos + contratos DB-gated (slice A1) — validação `workspace_id ∈ org` em upload/metadata, endurecimento de multipart/erros, alinhamento FE, e testes DB-gated (PG descartável + storage temporário) para happy path, isolamento/authz, validações, deleção e legacy. `dev@3efeff127`.
- **Ciclo 019 (PR #222, CI verde, mergeado):** wiring essencial busca/notificações (slice S1) — migração aditiva `messages.search_tsv` + GIN e fallback Postgres FTS em `/api/v1/search` quando Meilisearch indisponível (contrato preservado, tenant-safe), emissão best-effort de notificação in-app `Reply` em respostas de thread (pai válido, mesma org/canal, não deletado, não self), e contratos DB-gated (PG descartável) para busca/notificações. `dev@c5e2f4e8a`.
- **Ciclo 020 (PR #223, CI verde, mergeado):** extensão PG FTS para tarefas/arquivos (slice S1) — migração aditiva `tasks/files.search_tsv` + GIN parcial, fallback PG multi-entidade `message|task|file` em `/api/v1/search` (contrato preservado, tenant-safe, Meilisearch inalterado), e notificação in-app `Assignment` best-effort em transição efetiva de assignee (create/update, sem self/no-op explícito), com contratos DB-gated (PG descartável). `dev@0dcde353a`.
- **Ciclo 021 (PR #224, CI verde, mergeado):** contrato tri-state de `assignee_id` em `PATCH /tasks/{id}` (omit/no change, `null`/unassign, value/set) com notificação `Assignment` apenas em transição efetiva para assignee não-ator (sem unassign/self/no-op) e dedup best-effort de `Assignment` não lida `(user_id,target_id)`; hardening/contratos DB-gated do fallback PG de busca (normalização de tipos/limites/invariantes) e decisão explícita de precedence/paridade Meilisearch (indexação task/file diferida, fallback PG autoritativo quando indisponível). `dev@b5be7d16f`.
- **Ciclo 022 (PR #225, CI verde, mergeado em `dev@a85e2020f`):** dedup idempotente de notificações não lidas no banco (índice parcial único `(user_id,event_type,target_id)` + `ON CONFLICT DO NOTHING`, create conflict-safe) eliminando janela TOCTOU; degradação fail-open de busca (erro de query Meilisearch → fallback PG FTS, mantendo precedence quando saudável) com contrato explícito de freshness/paridade Meilisearch adiado; expansão do CI `db-tests` para contratos DB-gated de `search/notifications/files` (PG18 descartável). Sem mudanças no frontend canônico.

- **Ciclo 023 (PR #228, CI verde, mergeado em `dev@52160a539`):** contrato de busca Postgres-autoritativa — `/api/v1/search` sempre responde via PG FTS com `source: "postgres"`, Meilisearch mantido dormente/não-autoritativo; migração aditiva normalizando separadores `-`/`.`/`_` em `tsvector` (nomes hifenizados passam a casar por sub-token); `SearchConfig` default alinhado ao perfil Seed; contratos DB-gated determinísticos (inclusive com `SearchService` configurado e inalcançável). Sem mudanças no frontend canônico.

- **Ciclo 024 (PR #230, CI verde, mergeado em `dev@bf1766cb`):** verificação real do ID token OIDC — descoberta/JWKS com seleção por `kid`, assinatura/`iss`/`aud`/`exp`/`sub`/`nonce`, rejeição de JWK simétrico, allowlist exata de `redirect_uri` e identidade por `sub`; 5 contratos unitários determinísticos. Fecha o gap decisivo de "Users & Roles (OIDC)" para Seed v0.1.

- **Ciclo 025 (PR #231, CI verde, mergeado em `dev@d09d39c1`):** ADR-0001 de reconciliação Seed (mecanismos autoritativos + gate de verificação), LICENSE AGPL completo e NOTICE, `deny.toml`, README mechanism-neutral; FASE 0 CI e OTel honesto ficam para 026.

**NV/não exercitado:** smoke integrado em porta padrão (5432 ocupada externamente em ciclos recentes); entrega multi-nó/Valkey/NOTIFY e revalidação pós-handshake WS; `/messages/sync`/replay completo além do catch-up 015; quota agregada concorrente/transacional por org/workspace, consistência avançada de purge/cleanup storage↔DB e cobertura DB-gated ampliada de bordas (multipart/quota/cleanup); DMs UX; extensão de busca FTS para tarefas/arquivos, relevância/i18n/CJK e ACL de canal em busca; eventos/notificações adicionais (mentions/assignment/completion), dedup/idempotência/tx-coupling e delivery realtime/push/outbox; quota agregada concorrente/purge↔storage cleanup e cobertura DB-gated ampliada de arquivos; lacunas realtime pós-handshake/multi-nó/replay ampliado; OIDC/JWKS e e2e multi-cliente (o smoke Chromium único já está verde); validação de carga/OOM e drills de restore em 2vCPU/4GB; enforcement de limites do compose por runtime (`docker stats`).

### 3.4 Gaps prioritários (o que falta para o MVP P0)
- **Segurança/tenancy:** unificar autenticação/autorização/contexto de tenant nas rotas críticas (reduzir dependência de headers `X-User-ID`/`X-Organization-ID` não validados) e fechar lacunas OIDC/PKCE/JWKS conforme aplicável; session authority consistente no extrator.
- **Fluxos e2e núcleo:** consolidar caminho feliz verificável (workspace→canal→mensagem e/ou tarefa) com contratos estáveis frontend↔backend e realtime mínimo.
- **Compatibilidade dev/compose (parcialmente endereçado, ciclo 010):** compose/docs alinhados para PostgreSQL 18 (`uuidv7` nativo) e smoke evidenciado (rc=0) em caminho compatível; resta validar/operar em hosts sem conflito de porta padrão e orientar reset de volume PG16→18 quando aplicável.
- **Realtime:** fanout/assinatura efetiva para clientes WS (além de persistência/publicação pontual).
- **Arquivos:** suportar binário/upload/download real e alinhar quota/escopo.
- **Busca/notificações:** wiring de indexação e eventos→notificações para mutações core.
- **Opcionalidade/debloat e drift:** Postgres-first real, simplificar operação para Seed/VPS, reconciliar README/spec tasks e destino de `apps/web`.

## 4) Não-objetivos e guardrails

- Sem paridade com Macro e sem superfícies P2 como requisito do Seed.
- Sem dependências proprietárias obrigatórias; IA/integrações externas apenas opcionais/plugáveis.
- Sem stack pesada desnecessária para VPS barata; evitar microsserviços/infra complexa prematura.
- Sem reuso de código incompatível com AGPL e sem engenharia reversa não autorizada de componentes proprietários.
- Sem declarar “verde” sem evidência. **Push/PR/merge são decisão de máquina sob gates determinísticos obrigatórios (ADR-0003)** e não exigem autorização humana. Continuam exigindo autorização explícita: deploy/produção, publicação de tag/release, segredos e serviços pagos.

## 5) Histórico recente e próximo 80/20 (ciclos 035–038)

- **Ciclo 038 (em curso):** integridade do gate de merge autônomo — verificador determinístico dos checks obrigatórios, holdout da Dark Factory provando que filtro sem correspondência falha, e reconciliação destas docs com ADR-0003.
- **Ciclo 037 (PR #252/#253, mergeado em `dev@2f7d428c0`):** Rust 1.98.1 (UB de vtable), nomes de check únicos, pisos nos 6 legs DB (43 contratos), `docker-staging` sem `secrets` em `if:` e sem trigger de push, ADR-0003, proteção de `dev`/`main` com 4 required checks e auto-merge.
- **Ciclo 036 (PR #251):** gate de testes corrigido para `cargo test --workspace` (0 → 104 testes).

- **Ciclo 034 (PR #248, CI verde, mergeado em `dev@23ca350c`):** guard de `Origin` no WS + URLs runtime no FE + prova T8 isolada; ADR-0002 critério #2 marcado como atendido; #1/#3/#4 permanecem NV.

- **Ciclo 033 (PR #246, CI verde, mergeado em `dev@f89678d5`):** busca no header canônico ligada ao endpoint verificado, com testes unitários no gate do CI e drift documental fechado.

- **Ciclo 032 (PR #244, CI verde, mergeado em `dev@cecaf686`):** allowlist CORS backend com testes determinísticos e drift documental fechado; ADR-0002 #2 permanece NV.

- **Ciclo 031 (PR #242, CI verde, mergeado em `dev@aaa45536`):** versão centralizada, `release.yml` tag-only com SBOM (sem tag/publicação) e drift documental fechado.

- **Ciclo 030 (PR #240, CI verde incl. e2e-browser, mergeado em `dev@ab3fc007`):** 1 e2e smoke Chromium com minter feature-gated (`retries: 0`), CI não-required e integridade documental corrigida.

- **Ciclo 029 (PR #238, CI verde, mergeado em `dev@b8972c0e`):** clippy estrito `--all-targets`, ADR-0002 (Tauri deferido), drift 028 corrigido e smoke integrado executado com JWT fresco em portas isoladas (**rc=0**).

- **Ciclo 028 (PR #236, CI verde, mergeado em `dev@4ecf1459`):** FASE 0 fechado com store cargo-vet versionado + exceção `multer`, gate informativo, dependency-review e sweep OSV semanal; smoke com JWT fresco; drift residual corrigido.

1. **P0 — Release SBOM:** workflow tag-only draft-first + CycloneDX (preparado em 031; tag/publicação exigem autorização explícita).
2. **P1 — CORS allowlist:** backend `AllowOrigin::list` (032); não reivindicar critério ADR-0002 #2 sem verificação non-browser.
3. **P1 — Tauri:** ADR-0002 já adotada (deferral); critérios de reentrada em `docs/adr/0002-tauri-deferral-from-canonical-seed-frontend.md`.
4. **P2 — Supply chain:** promover cargo-vet a gate bloqueante + CODEOWNERS após janela de observação; load/OOM/restore em 2vCPU/4GB. (Clippy `--all-targets` já é gate verde desde 029.)
5. **NVs:** cross-engine ranking/snippet parity, `pg_trgm`/i18n/CJK e ACL de busca; JWKS rotation/real-OP.

Detalhes: `docs/research/2026-11-16-028-*.md`, `docs/adr/0001-seed-v01-mechanism-substitutions.md`, `ROADMAP.md`.

- **Ciclo 027 (PR #234, CI verde, mergeado em `dev@044f40c6`):** retirada do adapter PGMQ/Valkey não conectado, `TraceLayer` sem custo e fechamento do drift ADR/README/planos/specs.

1. **P0 — cargo-vet como gate de nova dependência:** versionar `supply-chain/` (Hoje gitignored), adicionar 1 exceção `multer` + 3 imports, primeiro informativo e depois bloqueante; CODEOWNERS.
2. **P1 — Advisory/SBOM:** job agendado OSV/Dependabot (sinal advisory, não gate) e CycloneDX em release.
3. **P1 — E2E browser:** mint de JWT com `jti` seedado via bin feature-gated, Playwright Chromium smoke `workspace→canal→mensagem→tarefa`; Tauri explicitamente adiado.
4. **P2 — Observabilidade/validação:** decisão OTLP real, smoke integrado com evidência, load/OOM/restore em 2vCPU/4GB.
5. **NVs:** cross-engine ranking/snippet parity, `pg_trgm`/i18n/CJK e ACL de busca; JWKS rotation/real-OP.

Detalhes: `docs/research/2026-11-16-027-*.md`, `docs/adr/0001-seed-v01-mechanism-substitutions.md`, `ROADMAP.md`.

- **Ciclo 026 (PR #232, CI verde, mergeado em `dev@9a60766f`):** gate Seed executável em CI (`fmt`, `cargo clippy --lib --bins -D warnings`, `cargo deny check bans licenses sources`), `deny.toml` corrigido para `AGPL-3.0-or-later`, constituição v1.3.0 mechanism-neutral, drift de ROADMAP/AGENTS fechado, ciclo 025 finalizado e deps OTel fantasmas removidas.

1. **P0 — Transporte de notificações:** retirar/gatear scaffolding PGMQ/Valkey não conectado (`flora-notifications`, `pgmq_queue`, XADD) em PR behavior-preserving, com gatilhos de reativação.
2. **P1 — Supply chain:** tornar `supply-chain/` versionado e adicionar 3 imports ao cargo-vet como gate de nova dependência; job `advisories` separado (RustSec via rede) e SBOM na release.
3. **P1 — E2E browser:** JWT fresco via seed/bootstrap, slim Chromium smoke `workspace→canal→mensagem→tarefa`, Tauri explicitamente adiado.
4. **P2 — Observabilidade/verificação:** `TraceLayer` sem exporter, decisão OTLP real, smoke integrado com evidência, load/OOM/restore em 2vCPU/4GB.
5. **NVs:** cross-engine ranking/snippet parity, `pg_trgm`/i18n/CJK e ACL de busca; JWKS rotation/real-OP.

Detalhes: `docs/research/2026-11-16-026-*.md`, `docs/adr/0001-seed-v01-mechanism-substitutions.md`, `ROADMAP.md`.

1. **P0 — FASE 0 em CI:** gate determinístico `cargo deny check bans sources` (verificado localmente) no workflow; licenças/auditoria completa dependem de acesso ao índice crates.io na CI; decidir as 455 isenções do `cargo-vet`.
2. **P1 — OTel honesto:** remover/corrigir `opentelemetry-otlp 0.22` (versão inexistente), adotar `TraceLayer` sem custo e sem coletor pesado, documentar NV.
3. **P1 — Transporte de notificações:** desativar/gatear o scaffolding PGMQ/Valkey não conectado ou decidir adoção com gatilhos explícitos.
4. **P2 — Verificação integrada:** smoke Chromium já verde (#240); restam load/OOM/restore em 2vCPU/4GB e e2e multi-cliente.
5. **NVs remanescentes:** cross-engine ranking/snippet parity, `pg_trgm`/i18n/CJK e ACL de busca; JWKS rotation/real-OP.

Detalhes: `docs/adr/0001-seed-v01-mechanism-substitutions.md`, `deny.toml`, `docs/research/2026-11-16-seed-*.md`, `ROADMAP.md`.

## Estado verificado — 2026-11-17T13:42Z (append-only)

- **Âncora:** `dev@04bf70bdd`, árvore limpa, 1 worktree. Gate autoritativo do alvo `python3 scripts/ci/check_gate_integrity.py` → **PASS** (4 required checks não-vácuos, pisos DB 12/4/8/8/5/6 = 43).
- **Contagens recontadas por `find` (não por prosa):** specs=37 (até `042`), assessments=34, validations=33, releases=33, bugs=4, research=135. A prosa acima ainda cita `001-033` — defasagem de 9 ciclos; registrada, não reescrita.
- **Gates SDD nativos (substituição A, sem importar a factory):** completeness PASS (37/37 com `spec.md`+`tasks.md`), unicidade de task IDs PASS (434 definições top-level + 47 subtasks), DAG PASS (0 arestas declaradas), converge append-only PASS (0 artefatos — vacuo).
- **Divergências conhecidas:** `plan.md` ausente em `025-042`; `analyze.md`/`converge.md` ausentes em todo o repo (N/A: nenhuma spec ≥088); validations/releases `043-046` sem spec correspondente; `.specify/feature.json` e `.specify/memory/STATE.md` ausentes; `Cargo.toml` declara 5 crates `flora*` (AGENTS.md cita 7) e pin `1.98.1` (AGENTS.md cita `1.98.0`).
- **Decisão de governança registrada (BLOCO 0.a):** manter alvo — CI GitHub Actions, CLI `gh`, gate `check_gate_integrity.py`. Factory `aa7600d` foi lida como fonte de ideias; nada foi materializado.
- **[NV]** Estado vivo de CI/branch protection/PRs em GitHub e Forgejo não verificado; aprovações, merges e smoke remotos permanecem NV.

## Estado verificado — 2026-11-17T14:34Z (append-only)

- **Âncora:** `github/dev@4ae58ccd2`, branch `feature/048-governance-drift`, árvore limpa no início do ciclo. Gate autoritativo `python3 scripts/ci/check_gate_integrity.py` → PASS.
- **Contagens por `find` nesta base:** specs=38 (inclui `047`/`048` locais), assessments=35, validations=30, releases=30, bugs=4, research=132. A prosa acima cita `001-033`; registrada, não apagada.
- **Correção de governança (ciclo 048):** `AGENTS.md` agora descreve 5 membros + raiz (6 manifests) e toolchain `1.98.1`, conforme `Cargo.toml:19` e o bug `rust-toolchain-pin-bump-1-98-1`. Nenhuma regra foi enfraquecida.
- **Dívidas:** ciclos `043-046` com validação/release sem spec nesta base; `plan.md` ausente em `025-042`; sem `analyze.md`/`converge.md` antes de 047; `docs/PROGRESSO.md`, `docs/research/index.md` e `index.md` ausentes; 4 bug reports já `applied`/`verified`.
- **Decisão A preservada:** CI GitHub Actions, CLI `gh`, gate `check_gate_integrity.py`. Factory `214f6ce0` lida como fonte, nada materializado.
- **[NV]** CI/PR/branch protection ao vivo e merges não verificados nesta base; PR #262 permanece em aberto em outro branch.

## Estado verificado — 2026-11-17T15:39Z (append-only)

- **Âncora:** `github/dev@55363b3ca` (PR #263 mergeado por outra sessão), branch `feature/049-local-logger`. Gate `check_gate_integrity.py` PASS.
- **Ciclo 049:** `logger.ts` passa a ser local-only (buffer 200 + `snapshot()`), eliminando os 404s silenciosos de `/api/v1/telemetry/logs`; contrato 002 reconciliado; teste `logger.spec.ts` no projeto `server` (41/41 no total).
- **Gates:** fmt/clippy/deny/build/test (111 passed), frontend check/lint/test/build — todos exit 0. `rg '/api/v1/telemetry/logs' apps/frontend/src` → 0 ocorrências.
- **Remoto verificado ao vivo:** PR #263 MERGED; PR #262 `DIRTY` (conflito) — não tocado nesta sessão. Demais estados remotos **[NV]**.
- **Dívidas restantes:** C4 `/users/invite` 404, C5 RBAC stub (decisão de dono), C6 RLS (autorização SE), dívidas de fase 043–046 e docs ausentes (`PROGRESSO`, `research/index`).

## Estado verificado — 2026-11-17T16:20Z (append-only)

- **Âncora:** `github/dev@b3bfda505` (todos os PRs anteriores mergeados), branch `feature/050-rate-limit-paths`. Gate `check_gate_integrity.py` PASS.
- **Ciclo 050:** rate limiter passa a casar os paths reais (`/api/v1/auth/login`, `/api/v1/auth/refresh`, `/api/v1/users/invite`) via classificador puro `classify_endpoint`; limites e janelas inalterados; 4 testes unitários novos.
- **Gates:** Rust 115 passed/0 failed/44 ignored; frontend 41/41; fmt/clippy/deny/build/check/lint/build exit 0.
- **Auditado:** falha C25 confirmada por comando: paths reais caíam no limite genérico; após a correção, classificação cobre login/refresh/invite/geral.
- **[NV]** Estado remoto/CI após este ciclo não verificado ao vivo nesta árvore. Factory `49f96e4a` lida como fonte, nada materializado.
- **Dívidas restantes:** N3 (FK de `memberships.role_id` + filtro de org), C4, C5 (decisão de dono), C6 (autorização SE).

## Estado verificado — 2026-11-17T17:35Z (append-only)

- **Âncora:** `github/dev@b3bfda505`, branch `feature/051-dead-invite-ui`. Gate `check_gate_integrity.py` PASS. PR #265 (ciclo 050) permanece `OPEN`/`CLEAN` nesta base e não foi tocado.
- **Ciclo 051:** removida a affordance morta de convite (`UserManager.svelte` + import/uso em settings). `rg 'UserManager|users/invite' apps/frontend/src` → 0. Cenário obsoleto em `specs/002/.../spec.md:34` marcado como não implementado, texto preservado.
- **Gates:** Rust 111 passed/0 failed/44 ignored; frontend 41/41; fmt/clippy/deny/build/check/lint/build exit 0.
- **Nota:** não havia falso sucesso — `client.ts` lança em não-2xx; o defeito era falha silenciosa mais affordance que sempre retornava 404. Nenhuma autorização de convite foi decidida.
- **Dívidas restantes:** N3 (FK/filtro de org, risco de migração), C5 (decisão de dono), C6 (autorização SE), `docs/PROGRESSO.md`/`research/index.md` ausentes.
- **[NV]** CI/PR/aprovações ao vivo após este ciclo. Factory `ebe0cb86` lida como fonte; nada materializado.

## Estado verificado — 2026-11-17T23:44Z (append-only)

- **Âncora:** `github/dev@01d822205` (dev local = remoto); branch `feature/052-osv-scan-ref-pin`. Gate autoritativo `check_gate_integrity.py` PASS (local + `--remote`: contextos dev/main conferem).
- **Ciclo 052:** próximo 80/20 do 051 executado — `@v2` (ref inexistente no action upstream) pinado em `@v2.7.1`, verificado por `git ls-remote` e pela doc oficial do Google. Diff de código: 1 arquivo, 1 linha.
- **Gates (23:42–23:43Z):** fmt/clippy/deny/build exit 0; test 105 passed/0 failed/51 ignored; frontend check 0/0, lint ok, unit 42/42, build exit 0.
- **Concorrência:** worktree própria em `.specify/queue/worktrees/osv-scan-ref-pin/`, ledger append-only, `.gitignore` ignora runtime. Nenhum trabalho alheio tocado.
- **Dívidas restantes:** C25b (6 testes DB sem leg no gate), V1 (DB legs fail-open), N3 (FK/filtro de org), C5 (decisão de dono), C6 (autorização SE); `docs/PROGRESSO.md`/`research/index.md` ausentes.
- **[NV]** CI/PR/aprovações ao vivo e execução real do job OSV; factory `d2bd958` lida como fonte, nada materializado.

## Estado verificado — 2026-11-18T00:10Z (append-only)

- **Âncora:** `github/dev@22f16d6ac`; branch `feature/053-db-gate-uncovered-legs`. Gate autoritativo `check_gate_integrity.py` PASS (local + `--remote` na base).
- **Ciclo 053:** 6 contratos DB antes órfãos (tasks 4, workspace 2) passam a ter legs no job `db-tests`; guardião valida 8 pisos / 49 total. Diff de código: 2 arquivos, 6+/2−. Nenhum required check renomeado.
- **Evidência DB real:** Postgres 18.6 local, DB temporário isolado `flora_053_verify`; 8 legs executados com env real → 50 testes (auth 13/12, demais no piso). DB `flora` alheio não tocado (checksum de migração alterado por outra sessão).
- **Gates:** fmt/clippy/deny/build exit 0; test 105 passed/0 failed/51 ignored; frontend check 0/0, lint ok, 42/42, build ok.
- **Dívidas restantes:** V1 (db legs fail-open sem env), auth floor 12<13, phase debts 001–009/025/035–046, `docs/PROGRESSO.md`/`research/index.md` ausentes; ADR-0003 ainda cita 43.
- **[NV]** CI/PR ao vivo e legs no runner; factory `d2bd958` lida como fonte, nada materializado.

## Estado verificado — 2026-11-18T01:13Z (append-only)

- **Âncora:** `github/dev@dd982cadc`; branch `feature/054-db-env-fail-closed`. Gate autoritativo `check_gate_integrity.py` PASS (8 pisos/49, `--remote` na base).
- **Ciclo 054:** job `db-tests` passa a ser fail-closed — `run_leg` exige as duas env de Postgres e o guardião exige que elas estejam declaradas. Diff de código: 2 arquivos, 6 linhas adicionadas, nenhum `.rs` tocado.
- **Prova determinística:** step extraído e executado sem env → exit 1 antes do cargo; com DB isolado → 8 legs verdes (50 testes); mutação removendo env → guardião RED. Durante a mutação, corrigi falso casamento da checagem com a própria linha `:?`.
- **Gates:** fmt/clippy/deny/build/test e frontend check/lint/unit/build — todos exit 0.
- **Dívidas restantes:** falso positivo local (`cargo test --ignored` sem env), auth floor 12<13, dívidas de fase 001–009/025/035–046, `docs/PROGRESSO.md`/`research/index.md` ausentes.
- **[NV]** CI/PR ao vivo e runner; factory `d2bd958` lida como fonte, nada materializado.

## Estado verificado — 2026-11-18T01:49Z (append-only)

- **Âncora:** `github/dev@d5d7ef5d`; branch `feature/055-auth-floor-thirteen`. Decisão 80/20 `(4×5)/(2×1)=10.0` registrada em STATE antes do ciclo; gate `check_gate_integrity.py` PASS (8 pisos/50).
- **Ciclo 055:** piso do leg `auth` elevado de 12 para 13 nos dois locais (workflow + guardião), eliminando a tolerância a 1 teste ausente; texto do guardião atualizado para 50 total. Diff: 2 arquivos, 3+/3−.
- **Evidência:** `--list` = 13; leg auth com Postgres real isolado = 13 passed; mutação lockstep → guardião RED; gates locais exit 0 (frontend 42/42).
- **Dívidas restantes:** ADR-0003 com texto 43 (governança), índice de research/PROGRESSO, N3 (1.0), C5/C6 (dono/SE).
- **[NV]** CI/PR ao vivo e leg no runner; factory `d2bd958` lida como fonte, nada materializado.

## Estado verificado — 2026-11-18T02:29Z (append-only)

- **Âncora:** `github/dev@94fcf19ca`; branch `feature/056-docs-research-index`. Decisão 80/20 `(2×5)/(3×1)=3.33` registrada em STATE antes do ciclo; gate autoritativo PASS (8 pisos/50).
- **Ciclo 056:** criados `docs/research/index.md` (135 entradas determinísticas, links válidos, idempotente) e `docs/PROGRESSO.md` (nota datada com contagens por `find`, gates, dívidas, **[NV]**). Zero código alterado.
- **Verificação:** verificador isolado encontrou contagens desatualizadas e `[NV]` ausente; corrigido na fonte e reverificado → PASS 3/3. Entradas 135, links 135, 0 duplicatas/ausentes.
- **Dívidas restantes:** ADR-0003/0006 (texto 43, aprovação de maintainer **[NV]**), `index.md` raiz, N3, C5/C6.
- **[NV]** CI/PR remoto; factory fonte `046e1f2a` (mutou desde `d2bd958`), nada materializado.

## Estado verificado — 2026-11-18T02:48Z (append-only)

- **Âncora:** `github/dev@97838cd9c`; branch `feature/057-dynamic-floor-total`. Decisão `(3×5)/(2×1)=7.5` registrada em STATE; gate autoritativo PASS (8 pisos/50, agora derivado de `FLOORS`).
- **Ciclo 057:** guardião determinístico imprime `len(FLOORS)`/`sum(FLOORS.values())` em vez de literal "eight"/"50". Diff: 1 linha em 1 arquivo; regex e falhas intactas.
- **Evidência:** mutação com 9º piso + leg → "all 9 ... (54 total)"; verificador isolado PASS 5/5; gates locais exit 0 (frontend 42/42).
- **Dívidas restantes:** ADR-0003/0006 (43, aprovação de maintainer **[NV]**), root `index.md` (2.5), N3 (1.0), C5/C6.
- **[NV]** CI/PR remoto; factory fonte `38f68266`, nada materializado.

## Estado verificado — 2026-11-18T03:08Z (append-only)

- **Âncora:** `github/dev@58921a337`; branch `feature/058-root-doc-index`. Decisão `(1×5)/(2×1)=2.5` registrada em STATE; gate PASS (8 pisos/50 derivados).
- **Ciclo 058:** criado `index.md` na raiz com 8 links relativos (26 linhas); verificador encontrou duplicação de conteúdo, corrigida e reverificada PASS.
- **Gates:** guardião PASS; fmt/clippy/deny/build/test exit 0; frontend 0/0, lint ok, 42/42, build ok.
- **Dívidas restantes:** ADR-0003/0006 (aprovação de maintainer **[NV]**), falso positivo local, N3, C5/C6.
- **[NV]** CI/PR remoto; factory `38f68266`, nada materializado.

## Estado verificado — 2026-11-18T03:31Z (append-only)

- **Âncora:** `github/dev@2730fd2dd`; branch `feature/059-db-tests-fail-local`. Decisão `(3×5)/(4×2)=1.875` registrada em STATE; gate PASS (8 pisos/50).
- **Ciclo 059:** 9 helpers `db_state()` falham com `anyhow::bail!` sem env de Postgres; 50 chamadores intactos. Diff: 8 arquivos `.rs`, 9+/30−. CI e gate inalterados.
- **Evidência:** sem env → exit 101 (tasks 0/4, auth 0/13); `--ignored --list` = 50; com DB isolado → 50 passed; verificador 5/5; fmt/clippy/deny/build/test e frontend exit 0.
- **Dívidas restantes:** ADR-0003/0006 (aprovação de maintainer **[NV]**), N3, C5/C6.
- **[NV]** CI/PR remoto; factory `1083d321`, nada materializado.

## Estado verificado — 2026-11-18T03:54Z (append-only)

- **Âncora:** `github/dev@262ac042f`; branch `feature/060-refresh-verified-counts`. Decisão `(2×5)/(2×1)=5.0` registrada em STATE; gate PASS (8 pisos/50).
- **Ciclo 060:** `PROGRESSO.md` ganhou contagens atualizadas por `find` (apêndice 03:51Z + correção 03:52Z; 37 inserções/0 remoções). Verificador PASS 6/6.
- **Escalados [NV]:** ADR-0003/0006 (aprovação de maintainer) e N3 (FK composto com órfãos [NV], ADR-0006/SE) — nenhum DDL/dado alterado.
- **Dívidas restantes:** N3 (escalado), C5/C6 (dono/SE), dívidas de fase 001–009/025/035–046.
- **[NV]** CI/PR remoto; factory `0cb34c4d`, nada materializado.

## Estado verificado — 2026-11-18T04:11Z (append-only)

- **Âncora:** `github/dev@7ed232c46`; branch `feature/061-dead-circuit-breaker`. Decisão `(2×5)/(3×2)=1.67` registrada em STATE; gate PASS (8 pisos/50).
- **Ciclo 061:** removido placeholder de circuit-breaker nunca compilado (68 linhas) + 2 campos de config órfãos + 1 variante de erro. Diff: 3 arquivos, 79 remoções/0 inserções. Princípio I (debloat).
- **Evidência:** grep 0 ocorrências em código; verificador 6/6; fmt/clippy/deny/build/test e frontend exit 0 (42/42).
- **Escalados [NV]:** ADR-0003/0006 (maintainer), N3 (SE/FK), C5/C6 (dono). Dívidas de fase não forjadas.
- **[NV]** CI/PR remoto; factory `0cb34c4d`, nada materializado.

## Estado verificado — 2026-11-18T04:31Z (append-only)

- **Âncora:** `github/dev@104c581f3`; branch `feature/062-escalation-register`. Decisão `(2×5)/(2×1)=5.0` registrada em STATE; gate PASS (8 pisos/50).
- **Ciclo 062:** `STATE.md` ganhou tabela canônica de escalonamentos (ADR-0003/0006, N3, C5/C6) e estado OSV ao vivo (active, id 420259367, 0 runs, cron semanal). Nenhum item bloqueado executado.
- **Verificação:** verificador 6/6; 25 inserções/0 remoções; fontes citadas conferidas; gates exit 0.
- **[NV]** aprovações de maintainer/SE/dono e execução futura do OSV; factory `4a5de2ce`, nada materializado.

## Estado verificado — 2026-11-18T04:50Z (append-only)

- **Âncora:** `github/dev@e1ff815bf`; branch `feature/063-validate-osv-run`. Decisão `(2×5)/(2×2)=2.5` registrada em STATE; gate PASS (8 pisos/50).
- **Ciclo 063:** pin `@v2.7.1` do OSV validado por execução real (run 44239662140, `success`, 04:46:43Z→04:47:13Z, ref `dev`); [NV] de 052 fechado por apêndice, histórico preservado.
- **Ressalva:** `fail-on-vuln: false` — `success` indica scan/upload concluídos, não zero vulnerabilidades.
- **Escalados [NV]:** ADR-0003/0006, N3, C5/C6 — não executados.
- **[NV]** CI/PR remoto; factory `b5bc7265`, nada materializado.

## Estado verificado — 2026-11-18T11:29Z (append-only)

- **Âncora:** `github/dev@448090327`; branch `feature/064-n3-org-scoped-roles`. Autorização SE em STATE 11:13Z; gate PASS (8 pisos/51).
- **Ciclo 064:** N3 camada 1 (org-scoping de papéis em 9 call sites + cache) e camada 2 (UNIQUE + FK composta `ON DELETE RESTRICT` com pré-voo fail-closed). Auditoria local: 0 órfãos/0 cross-org; produção **[NV]**.
- **Evidência:** DB limpo rejeitou cross-org/órfão e delete em uso; DB sujo abortou migration; novo contrato + 8 legs = 51 testes; verificador 7/7.
- **A seguir (autorizados):** ADR-0003/0006 (patch), C5 (`RoleWrite`), C6 (canário sem produção).
- **[NV]** CI/PR remoto; factory `ce3d4213`, nada materializado.

## Estado verificado — 2026-11-18T13:09Z (append-only)

- **Âncora:** `github/dev@aef13277a`; branch `feature/065-adr-floor-alignment`. Autorização SE em STATE; gate PASS (8 pisos/51).
- **Ciclo 065:** ADR-0003/0006 alinhados a `13/4/8/8/5/6/4/2 — total 51`; divergência 50→51 registrada sem reescrever histórico.
- **Gates:** guardião PASS, fmt/clippy/deny/build/test exit 0, frontend 42/42.
- **Pendentes autorizados:** C5 (`RoleWrite`), C6 (canário RLS sem produção). **[NV]** CI/PR remoto.

## Estado verificado — 2026-11-18T14:50Z (append-only)

- **Âncora:** `github/dev@8d0cb64b0`; branch `feature/066-rbac-role-write`. Autorização SE em STATE; gate PASS (8 pisos/51).
- **Ciclo 066:** CRUD de papéis real em `rbac.rs` com `RoleWrite || OrgAdmin`, builtins imutáveis, tenant da sessão; 1 arquivo de produção (194+/25−).
- **Gates:** 5 testes unitários, fmt/clippy/deny/build/test exit 0, frontend 42/42.
- **Pendente autorizado:** C6 canário RLS (sem produção). **[NV]** CI/PR remoto.

## Estado verificado — 2026-11-19T01:58Z (append-only)

- **Âncora:** `dev@cbad031b5` = `github/dev@cbad031b5`; gate autoritativo PASS (8 pisos / 51), `--remote` confirma os 4 required contexts.
- **Intervalo verificado:** `specs/001`–`specs/067` (58 diretórios / 280 arquivos), assessments 55, validations 54, releases 54, research 137 (sem `index.md`). As citações históricas a 001–033 neste documento permanecem como registro daquela data.
- **Ciclo 068:** sweep documental — contagens corrigidas no índice de research e no PROGRESSO; comentário obsoleto em `rbac.rs` corrigido. Nenhuma mudança de comportamento, gate, ADR ou constituição.
- **[NV]** CI futura, Forgejo, produção e aprovações; reconsultar ao vivo antes de qualquer merge.

## Estado verificado — 2026-11-19T04:22:55Z (ciclo 072; append-only)

- **Âncora de início:** `dev@cdf50eaff` (antes da criação de `feature/072-verified-state-refresh`); gate autoritativo `python3 scripts/ci/check_gate_integrity.py` PASS às `04:14:31Z` (4 required checks, 8 pisos / 51).
- **Contagens reais por `find`:** `specs/` 61 diretórios, `.specify/assessments/` 58, `.specify/validations/` 57, `.specify/releases/` 57, `.specify/bugs/` 4, `docs/research/` 137 arquivos sem `index.md` (138 com ele). Intervalo de specs: 001–070.
- **Ciclos 069/070:** 069 eliminou por evidência a dívida de indexação 047+ (137 arquivos = 137 links, `missing=[]`); 070 substituiu o contrato RBAC vácuo por 3 contratos DB-gated. Ambos fechados com validate/release.
- **Histórico:** as citações 001–033 e as notas 01:58Z/02:10Z permanecem intactas; esta nota apenas as sucede.
- **[NV]** CI futura, Forgejo, produção, aprovações e status remoto. Nenhum merge foi feito neste ciclo.

### Correção append-only — 2026-11-19T04:23:44Z (ciclo 072)

A nota `04:22:55Z` registrou contagens medidas **antes** da materialização dos
artefatos do ciclo 072. Estado final verificado por `find`: `specs/` **62
diretórios**, assessments **59**, validations **58**, releases **58**, bugs
**4**, research **137** arquivos sem `index.md` (138 com ele). A nota anterior
permanece como registro do momento da medição; nenhuma linha foi reescrita.

## Estado verificado — 2026-11-20 (ciclo 085; append-only)

- **Âncora:** `feature/085-local-first-seed@38184fa50`; gate autoritativo local PASS (4 required checks, 8 pisos / 51).
- **Contagens por `find`:** `specs/` 75 diretórios, `.specify/assessments/` 72, `.specify/validations/` 70, `.specify/releases/` 70, `.specify/bugs/` 4, `docs/research/` 137 sem `index.md` (138 com ele).
- **Ciclo 085:** first-seed local one-time bootstrap concluído com evidência local — clippy/contratos/vitest validados e E2E real `POST /api/v1/bootstrap` → `201`, segunda chamada → `409`, `GET /api/v1/tasks` com token → `200`. Fluxo de login OIDC existente permanece inalterado (`SC-005`).
- **FR-012:** exceção documentada — sem verificação de e-mail no bootstrap, exclusivamente em instalação vazia; ver `docs/governance/2026-11-20-085-fr-012-bootstrap-sem-verificacao-email.md`.
- **Histórico preservado:** citações 001–033 e cifras 55/54, 58/57, 59/58, 61/62/69/72 permanecem como registro das respectivas datas; esta nota apenas as sucede.
- **[NV]** CI futura, Forgejo, produção e aprovações; nenhuma afirmação sobre estado remoto ao vivo.

### Revalidação determinística — 2026-11-20T09:34Z

- Alvo operacional confirmado: `/home/luis/development/MDMV/projetos/flora`; cwd `Arquivados/flora` é decoy sem `.specify/`. Gate `check_gate_integrity.py` PASS; PR #309 com 12 check-runs concluídos (11 success, 1 skipped) e `mergeable=clean`.
- Contagens recontadas: `specs/` 75, assessments 72, validations **71**, releases **71**, bugs 4, research 137 sem índice (138 com ele). As cifras 70/70 acima são do snapshot 03:27Z e permanecem como histórico.
- Proteção de `dev` verificada via `gh api`: 4 checks obrigatórios, `enforce_admins=true`, `required_pull_request_reviews=null`. A policy deste prompt ainda exige aprovador distinto; como não há reviews, merge não foi realizado. **[NV]** produção/Forgejo.

### Estado verificado — 2026-11-22 (ciclo 114; append-only)

- Recontagem via `find` (`feature/114-wcag-ci-guard`): `specs/` 104 diretórios (556 arquivos), `.specify/assessments/` 102 (428), `.specify/validations/` 100 (106 pré-`evidence.md`), `.specify/releases/` 100 (100), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 114: asserção WCAG 2.2 AA obrigatória em `seed-flow.e2e.ts` + correções e auditoria da rota `/files` (issues `#373`..`#377`), sem alterar required checks ou desativar regras axe.
- Gate local: `check_gate_integrity.py` PASS (4 required checks, 10 legs / 77 pisos); `svelte-check` 0/0; `lint` exit 0; Vitest `server` 15/53; `vite build` exit 0.
- **[NV]** CI remoto, ACR, modo escuro, staging real e produção; histórico preservado.

### Estado verificado — 2026-11-23 (ciclo 115; append-only)

- Recontagem via `find` (`feature/115-files-list-persistence`): `specs/` 105 diretórios (562), `.specify/assessments/` 103 (433), `.specify/validations/` 101 (109 pré-`evidence.md`), `.specify/releases/` 101 (101), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 115: listagem `GET /api/v1/files?workspace_id=<uuid>[&limit=<n>]` com guarda `ensure_member` + `ensure_workspace_in_org`, contrato `db_list_files_scoped_to_workspace_and_org`, lockstep `files: 6 -> 7` (78 pisos) e persistência em `/files` + Briefing de Compreensão (`tenant`) (`#379`..`#383`), sem alterar required checks.
- Gate local (`task-402`): `check_gate_integrity.py` PASS (4 required checks, 10 legs / 78 pisos); `cargo fmt`/`clippy`/`flora-api files::tests` `2 passed`; `svelte-check` 0/0; `lint` exit 0; Vitest `server` `16/58`; `vite build` exit 0.
- **[NV]** CI remoto (`db-tests`, `e2e-browser`), ACR, modo escuro, staging real e produção; histórico preservado.

### Estado verificado — 2026-11-23 (ciclo 116; append-only)

- Recontagem via `find` (`feature/116-chat-author-identity`): `specs/` 106 diretórios (568), `.specify/assessments/` 104 (438), `.specify/validations/` 102 (112 pré-`evidence.md`), `.specify/releases/` 102 (102), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 116: lookup em lote `UserRepository::find_by_ids` e identidade real de autores (`sender_name`/`sender_avatar_url`) em REST (`channels.rs`), WebSocket (`websocket.rs`) e `ChatLayout.svelte`, contrato DB `db_messages_include_author_display_name_across_post_list_and_catchup`, lockstep `messaging: 4 -> 5` (79 pisos) e Briefing de Compreensão (`tenant`) (`#385`..`#389`), sem alterar required checks.
- Gate local (`task-637` + `task-673`): `check_gate_integrity.py` PASS (4 required checks, 10 legs / 79 pisos); `cargo fmt`/`clippy`/`cargo test --workspace`; `svelte-check` 0/0; `lint` exit 0; Vitest `server` `17/64`; `vite build` `26.46s`.
- **[NV]** CI remoto (`db-tests`, `e2e-browser`), ACR, WS multi-usuário em E2E, modo escuro, staging real e produção; histórico preservado.

### Estado verificado — 2026-11-23 (ciclo 117; append-only)

- Recontagem via `find` (`feature/117-notifications-ui-and-honest-navigation`): `specs/` 107 diretórios (573 arquivos), `.specify/assessments/` 105 (443), `.specify/validations/` 103 (116 com `evidence.md`), `.specify/releases/` 103 (103), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 117 (`240/625`): escopo explícito por `organization_id` em `/api/v1/notifications` (`ensure_member`, fail-closed `404` cross-org, `target_url`, `POST /read-all`), contrato `db_notifications_org_scoped_target_url_and_read_all` com trava lockstep `notifications: 5 -> 6` (80 pisos), rota `/notifications` + badge reativo + remoção de atalhos placeholder (`/dms` e drawer de IA) + `/dms` honesto + Passos 6 e 7 E2E com WCAG 2.2 AA e Briefing de Compreensão (`tenant`) (`#391`..`#395`, [PR #396](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/396)), sem alterar required checks.
- Gate local e CI (`task-331`, `task-496`, `45174768424`, `45174768337`, ACR `dfa9e102`): `check_gate_integrity.py` PASS (4 required checks, 10 legs / 80 pisos); `db-tests` `80/80` (`notifications: 6/6`); `e2e-browser` `4 passed` + WCAG `sem achados`; Vitest `server` `18/71`; `vite build` `25.33s`; ACR `APROVADO`.
- **[NV]** Tema escuro real, staging real e produção; histórico preservado.

### Estado verificado — 2026-11-23 (ciclo 118; append-only)

- Recontagem via `find` (`feature/118-oidc-callback-mock-idp-exchange`): `specs/` 108 diretórios (578 arquivos), `.specify/assessments/` 106 (448), `.specify/validations/` 104 (119 com `evidence.md`/`validate.md`), `.specify/releases/` 104 (104), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- Ciclo 118 (`2000/3125`, fecha `BF-01`): `VerifiedOidcIdentity`/`exchange_code_and_verify_id_token` em `flora-api/src/oidc.rs`, bloqueio `401` para contas inativas e conflito de `oidc_subject` em `auth.rs`, servidor `MockOidcIdpServer` (`Ed25519`/PKCE `S256`) em `flora-tests/src/oidc_mock.rs`, substituição dos placeholders em `registration.rs`, `2` novos contratos DB `db_oidc_callback_*` com trava lockstep `auth: 23 -> 25` (`82` pisos) e Briefing de Compreensão (`auth`) (`#399`–`#402`).
- Gate local (`task-1190`): `check_gate_integrity.py` PASS (4 required checks, 10 legs / 82 pisos); `cargo fmt`/`clippy`/`deny`/`cargo test --workspace` (`flora-api` `48`, `flora-core` `35+21`, `flora-tests` `36/82 ignored`); `contract::auth::db_` `25 passed; 0 failed` em Postgres 18.7.
- **[NV]** CI remoto do PR 118, ACR independente, instância Zitadel externa real e deploy/produção; histórico preservado.


### Adendo Rodada 2 — 2026-11-23 (ciclo 118, append-only)

- Remediação ACR PR `#403` (`72547119`): `UserRepository::set_oidc_subject_if_absent` atômico, `email_verified == Some(true)` obrigatório, `oidc_http_client()` (`Policy::none()` + timeouts), checagem de `issuer` no Discovery, `validate_jwks_uri` estrita contra prefix bypass/userinfo, sanitização de `Error::OidcProvider` e cobertura ampliada (`task-1323`: `flora-api` `50`, `contract::auth::db_` `25/25`, `check_gate_integrity.py` PASS `82` pisos). **[NV]**: ACR Rodada 2, CI remoto pós-remediação e Zitadel externo real.


### Estado verificado — 2026-11-24 (ciclo 119; append-only)

- Recontagem via `find` (`feature/119-rbac-roles-admin-ui` sobre `github/dev@42c38bf52`): `specs/` `109` diretórios (`583` arquivos), `.specify/assessments/` `107` (`453`), `.specify/validations/` `105` (`122`), `.specify/releases/` `105` (`105`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- Ciclo 119 (`1280/3125`, UI CRUD de papéis RBAC de `BF-02` concluída): `RoleItem`, `utils/roles.ts`, `api/roles.ts`, `RoleStore.svelte.ts` (`9/9` Vitest), `RoleManager.svelte` + chaves `pt-BR` em `/settings`, ajuste `:root --primary`/`--ring` (`152 76% 25%`, `5.85:1` em tema claro), Passo 9 E2E Chromium + WCAG 2.2 AA (`18-settings-roles-dark.png` e `19-settings-roles-light.png` em Gist público) e Briefing `auth`/`rbac` (`#405`–`#408`), SemVer `0.10.1 -> 0.11.0`.
- Gate local (`[EV]`, `task-1679`, `task-1692`): `bun run check` (`0/0`), `bun run lint` (exit `0`), Vitest `server` (`19` arquivos / `80` testes), `vite build` (`15.92s`), `check_gate_integrity.py` PASS (`82` pisos), `check_deploy_workflows.py` + `--self-test` PASS, e `bun run test:e2e` (**`4 passed (59.9s)`**, **`14/14` WCAG 2.2 AA: `sem achados`**).
- **[NV]** CI remoto do PR 119 em `dev`, ACR independente, promoção `dev -> main` e deploy/produção no Coolify; histórico preservado.


### Estado verificado — 2026-11-24 (ciclo 120; append-only)

- Recontagem via `find` (`feature/120-hitl-receipt-http-endpoint` sobre `github/dev@e47983874`): `specs/` `110` diretórios (`588` arquivos), `.specify/assessments/` `108` (`458`), `.specify/validations/` `106` (`125`), `.specify/releases/` `106` (`106`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- Ciclo 120 (`2000/3125`, **`BF-03 -> fechado`**): mapeamento `Error::ServiceUnavailable` → `503` sanitizado (`flora-core/src/error.rs`), endpoint RBAC `POST /api/v1/hitl/receipts` (`flora-api/src/routes/{hitl.rs,mod.rs}`) com `#[serde(deny_unknown_fields)]`, `operator_id` exclusivo da sessão e fail-closed sem vazamento, `3` contratos PostgreSQL 18 (`hitl: 3`, trava lockstep `82 -> 85`), Briefing `auth / rbac / hitl` (`#411`–`#413`) e SemVer MINOR `0.11.0 -> 0.12.0`.
- Gate local (`[EV]`, `task-1870`, `task-1883`): `fmt`, `clippy -D warnings`, `cargo deny`, `cargo test --workspace` (`flora-api` `53`, `flora-core` `36+21`, `flora-tests` `36/85 ignored`), `check_gate_integrity.py` (`PASS`, `85` pisos), `check_deploy_workflows.py` + `--self-test` (`PASS`) e `contract::hitl::db::db_` **`3 passed; 0 failed`**.
- **[NV]** CI remoto do PR 120 em `dev`, ACR independente, promoção `dev -> main` e deploy/produção no Coolify; histórico preservado.


### Estado verificado — 2026-11-24 (ciclo 121; append-only)

- Recontagem via `find` (`feature/121-settings-theme-selector` sobre `github/dev@2ff91e229`): `specs/` `111` diretórios (`593` arquivos), `.specify/assessments/` `109` (`463`), `.specify/validations/` `107` (`128`), `.specify/releases/` `107` (`107`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- Ciclo 121 (`1500/3125`, **`BF-04 -> fechado`**): `utils/theme.ts` (`flora.theme`), `ThemeStore.svelte.ts` (`4/4` TDD), `ThemeSelector.svelte` + `pt-BR.ts` em `/settings`, contraste `:root --destructive: 0 84.2% 40%`, polimento `RoleManager.svelte`, Passo 9 E2E clicando em `Claro`/`Escuro` + `page.reload()` + Gist `62253fe7a30a00b665e8277ae7b719cf`, SemVer MINOR `0.12.0 -> 0.13.0` (`#415`–`#418`).
- Gate local (`[EV]`, `task-2015`, `task-2049`, `task-2063`): `bun run check` (`0/0`), `bun run lint` (exit `0`), Vitest `server` (`20` arquivos / `84` testes), `vite build` (`1m 2s`), `check_gate_integrity.py` (`PASS`, `85` pisos), `check_deploy_workflows.py` + `--self-test` (`PASS`), e `bun run test:e2e` (**`4 passed (1.4m)`**, **`14/14` WCAG 2.2 AA: `sem achados`**).
- **[NV]** CI remoto do PR 121 em `dev`, ACR independente, promoção `dev -> main` e deploy/produção no Coolify; histórico preservado.


### Estado verificado — 2026-11-24 (ciclo 122; append-only)

- Recontagem via `find` (`feature/122-org-members-rbac-management` sobre `github/dev@8f984adb7`): `specs/` `112` diretórios (`598` arquivos), `.specify/assessments/` `110` (`468`), `.specify/validations/` `108` (`131`), `.specify/releases/` `108` (`108`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- Ciclo 122 (**`BF-02 -> fechado`**, conclui todos os itens acionáveis do `backlog_de_fechamento`): `MembershipRepository::update_role`, `GET/POST /api/v1/roles/members`, hardening de `assign_role`/`revoke_role` (`403` auto-rebaixamento/auto-revogação), lockstep DB `rbac: 3 -> 5` (`85 -> 87`), `MemberStore.svelte.ts` (`5/5` TDD) + `MemberManager.svelte` + `pt-BR.ts` em `/settings`, Passo 10 E2E (`4 passed`, `15/15` WCAG `sem achados`, Gist `2458075a6526da72fd23bd43cf9f2fda`), Briefing `auth`/`rbac` (`#420`–`#423`) e SemVer MINOR `0.13.0 -> 0.14.0`.
- Gate local (`[EV]`): `fmt`/`clippy`/`deny`/`test --workspace` (`flora-api 55`, `flora-core 36+21`), `contract::rbac::db::db_` **`5/5`**, `check_gate_integrity.py` (`PASS`, `87` pisos), `check_deploy_workflows.py` (`PASS`), `bun run check`/`lint`/`test:unit` (`21/21` / `89/89`)/`build`/`test:e2e`.
- **[NV]** CI remoto do PR 122 em `dev`, ACR independente, promoção `dev -> main` e deploy/produção no Coolify; histórico preservado.

## Estado verificado — 2026-12-01 (ciclo 134; append-only)

- **`[EV]`** Fase 0g do RLS concluída no código: seis handlers de arquivos na `TenantTx`, upload com staging fora da transação, métodos `*_in_tx` no repositório/serviço e contrato `files` 8/8; gate PASS 11/92.
- **`[NV]`** CI remoto, ACR, merge em `dev`, promoção `dev→main` e deploy.

## Estado verificado — 2026-12-01 (ciclo 135; append-only)

- Ciclo 135 (`135-password-generator`, `#462..#465`, `0.20.0 -> 0.21.0`): adiciona gerador CSPRNG de senhas fortes (~142,9 bits, zero homóglifos, WCAG 2.2 AA) no First Seed Bootstrap e na criação de usuários locais em `/settings` (`POST /api/v1/roles/members` sob `TenantTx`, anti-takeover `409`). **[NV]** CI remoto, ACR e produção.

## Estado verificado — 2026-12-01 (ciclo 136; append-only)

- Ciclo 136 (`136-rls-rbac-hitl`, `#467..#469`, `0.21.0 -> 0.22.0`): `rbac.rs` (9 handlers) e `hitl.rs` agora operam em `TenantTx` única com GUC `app.current_organization_id` vinculado e sem vazamento no pool (`rbac: 6/6`, `hitl: 3/3`, `93` contratos). **[NV]** CI remoto, ACR e produção.

## Estado verificado — 2026-12-01 (ciclo 137; append-only)

- Ciclo 137 (`137-password-generator-qualification`, `#471..#472`, `0.22.0 -> 0.23.0`): gerador de senhas fortes qualificado com pesquisa multilíngue (13 jurisdições) e endurecido contra lockout no Bootstrap, vazamento auditivo e conflito de cofre em `/settings`. **[NV]** CI remoto, ACR e produção.

## Estado verificado — 2026-12-01 (ciclo 138 — fechamento Fase 0 RLS; append-only)

- Ciclo 138 (`138-rls-ws-org`, `#474..#475`, `0.23.0 -> 0.24.0`): **Fase 0 do `RLS-01` 100% concluída** em todo o perímetro tenant (`org.rs`, `websocket.rs`, `select_organization`, `rbac.rs`, `hitl.rs`, `files.rs`, `search.rs`, `notifications.rs`, `channels.rs`, `tasks.rs`, `workspace.rs`). **[NV]** CI remoto, ACR e produção.

## Estado verificado — 2026-12-01 (ciclo 139; append-only)

- `[EV]` Ciclo 139 (`139-collaborative-workspace-tasks`) fecha `BF-TASK-01`: `GET /api/v1/tasks?workspace_id=` lista todas as tarefas ativas do workspace (com `assignee_name`, filtro `assignee_id` opcional); `/tasks` ganha seletor de status sem arraste (WCAG 2.2 SC 2.5.7), responsável, filtro e exclusão confirmada.
- `[EV]` Local: contratos `tasks 8/8`, `notifications 6/6`, `check_gate_integrity.py` 11 legs / 94 total, Vitest server 100 testes, Playwright Chromium 4 passed com 0 achados WCAG 2.2 AA. Evidência: `.specify/validations/139-collaborative-workspace-tasks/evidence.md`.
- `[EV]` Contagens por `find`: assessments=117, specs=124, validations=134, releases=120.
- `[NV]` CI remoto no head do PR, ACR independente e promoção `dev -> main`.
- Release proposta `0.24.0 -> 0.25.0` (documental; bump/tag ficam com o SWE).

### Estado verificado — 2026-12-02 (auditoria de completude; append-only)

**Escopo:** código, CI remoto, produção e gates locais em `dev@7b975f2b9a`. Rust local `1.100.0` (pin `1.98.1`); PostgreSQL `18.6`.

- `[EV]` Ciclos 140–147 entregues e mesclados: 140 (task board), 141 (autoria/edição/exclusão de mensagens), 142 (landing pública e `/login`), 143 (respostas órfãs), 144 (títulos por rota), 145 (guarda de pai de thread), 146 (DMs 1:1 REST) e 147 (polish de DMs). O 147 é polish sobre o 146, sem `spec/validate/release` próprios.
- `[EV]` Artefatos: `specs/` 131 diretórios (até 147), `.specify/assessments/` 124, `.specify/validations/` 141, `.specify/releases/` 127, `docs/adr/` 8.
- `[EV]` Verificação local: `cargo test --workspace` 148 passed / 108 ignored; 107/107 contratos DB em PG18 novo; `check_gate_integrity.py` PASS (12 legs/107); `check_deploy_workflows.py` + self-test PASS; frontend `check` 0/0, ESLint/Prettier-fonte limpos, Vitest server 117 testes, build ok.
- `[EV]` Produção: `check_endpoints.py` `ok=true` com todos os probes `200` e CORS/`apiBaseUrl` exatos. CI remoto e deploy staging/produção verdes em `dev`/`main` no dia.
- `[NV]` E2E Playwright autenticado, IdP real, ACR independente, Valkey/Meilisearch em runtime e teste de carga/OOM.

#### P0 (MVP 80/20) — estado por pilar

| Pilar | Estado | Evidência / limite |
|---|---|---|
| Identidade/tenancy | Implementado | OIDC PKCE S256 + ID token/JWKS + sessões DB com `jti` revalidado; Argon2id local; RBAC; guards de tenant. RLS sem policies ativas. |
| Comunicação | Implementado (DMs parcial) | Canais, threads, edição/exclusão, WS com Origin/sessão/revalidação; DMs 1:1 REST, sem realtime/sidebar/não lidos/anexos. |
| Tarefas | Implementado | CRUD, listagem por workspace, assignee tri-state, status, notificação de atribuição. |
| Arquivos | Implementado | Upload/download streaming, SHA-256, MIME/tamanho/quota, storage local e `TenantTx`. |
| Busca | Implementado (PG FTS) | Mensagens/tarefas/arquivos; `source: "postgres"`; Meilisearch dormente sem indexação. |
| Notificações | Implementado | In-app, dedup DB, marcar lida/todas. |
| Operabilidade | Parcial | Compose profiles, health/ready/live, `/metrics` com contadores agregados reais (sem OTLP), backup/restore documentado; sem carga 2 vCPU/4 GB. |

#### P1 e P2

- **P1:** RBAC administrativo, tema e settings já existem; continuam ausentes notas/documentos markdown, permissões finas/compartilhamento, import/export, digest/email e observabilidade real. Estimativa: ~25% dos itens declarados.
- **P2:** inalterado e adiado por decisão: cliente de email completo, calls/transcrição, CRM/databases, canvas, agentes/IA com memória/rotinas, integrações profundas e paridade Macro.

#### O que falta para o Seed estar completo

1. Release real: bump lockstep dos 6 manifestos (hoje `0.1.0`), tag `vX.Y.Z` e release; docs citam `0.26.4` sem tag.
2. Fechar decisões Tier 4: policies RLS (`BF-05`), expiração do bootstrap wildcard (`BF-06`), rate limiting por IP/proxy e política 403-vs-404 cross-org.
3. DMs: navegação, realtime, não lidos, edição/exclusão e anexos.
4. Reconciliar README/ROADMAP/OBJETIVO (contagens antigas, fases e cabeçalhos).
5. Ampliar verificação: E2E autenticado em produção/staging, IdP real, carga/OOM e observabilidade.

#### Não-objetivos (inalterados)

Sem paridade com Macro; sem dependências proprietárias obrigatórias; sem stack pesada/microsserviços para VPS barata; sem reuso incompatível com AGPL ou engenharia reversa; sem declarar verde sem evidência; deploy/produção, tag/release, segredos e serviços pagos exigem autorização explícita. Tauri é **futuro/deferido** (ADR-0002), não um “nunca”.

## Estado verificado — 2026-12-12 (auditoria completa do operador; append-only)

- **`[EV]`** Checkout local `dev@492bed37e0` (ciclo 199) com suíte não-DB verde
  (`cargo test --workspace` 208 passed / 169 ignored), gate de integridade PASS
  (15 legs / 156 contratos descobertos) e produção respondendo 200 em todos os
  probes (`check_endpoints.py ok=true`). Remoto à frente: `github/dev@3609a901a4`
  (+208 commits, ciclos 200–224) e `github/main@13d9a8d4c3` com CI + deploy de
  produção verdes hoje; **0 PRs abertos**; 5 worktrees (1 ativo e sujo no ciclo
  225/207, 3 antigos limpos 537 commits atrás). Falhas recentes de CI/CD são
  concentradas nos workflows de deploy Coolify (build arm64), não nos required
  checks dos heads atuais.
- **P0 — revalidação:** pilares implementados (identidade/tenancy, canais/
  threads/DMs REST, tarefas, arquivos, busca PG FTS, notificações in-app,
  operabilidade compose/health/metrics). O que ainda falta para o P0 estar
  *totalmente* fechado:
  1. **Ativação RLS em runtime** (ADR-0006): pool `flora_app` `NOBYPASSRLS` +
     lookup de sessão `SECURITY DEFINER` — decisão Tier 4; hoje o isolamento
     efetivo é aplicacional.
  2. **Fiação IdP→tenant**: `idp_org_id` pronto no schema/repositório, sem uso
     no callback OIDC; IdP real (Zitadel) nunca exercitado fora do mock.
  3. **DMs completas**: realtime, não-lidos, edição/exclusão e anexos.
  4. **Resíduos**: quota agregada concorrente e consistência purge storage↔DB,
     replay WS além do catch-up, hub multi-nó autoritativo, convite por e-mail.
  5. **Verificação operacional**: carga/OOM em 2 vCPU/4 GB, E2E autenticado em
     staging/produção; release real (tag `vX.Y.Z` lockstep) segue ato humano.
- **P1 — o que falta:** documentos/notas completos, permissões finas e
  compartilhamento, import/export amplo, digest/e-mail opcional e
  observabilidade real (exporter OTLP) — estimativa inalterada de ~25% dos
  itens declarados (auditoria de 02/dez).
- **P2 — inalterado/adiado por decisão:** cliente de email completo,
  calls/transcrição, CRM/databases, canvas, agentes/IA, integrações profundas
  e paridade Macro; Tauri/desktop/mobile deferido por ADR-0002.
- **`[NV]`** Estado dos ciclos 200–224 remotos além dos subjects dos commits,
  execução E2E em produção, e qualquer afirmação sobre Forgejo além do workflow
  de mirror verde.

## Estado verificado — 2026-12-12 (rechecagem ao vivo ~23:14Z; append-only)

- **`[EV]`** Checkout local `dev@492bed37e0` (ciclo 199) segue a base auditada
  acima; `github/dev@ab21396184` está 439 commits à frente e
  `github/main@d9522380c9` é seu ancestral. Produção
  (`check_endpoints.py` com as URLs do runbook) responde `ok=true` (7 probes
  200), rodando o código remoto — não este checkout. PR aberto: `#856`
  (promoção `dev → main`, ciclo 231 "SECURITY DEFINER prep").
- **O que falta para o objetivo P0 estar total e definitivamente fechado**
  (nada disto é novo; é a lista da auditoria de hoje mais cedo, revalidada):
  1. **Ativação RLS em runtime** (ADR-0006 passo 2): pool `flora_app`
     `NOBYPASSRLS` + lookup de sessão `SECURITY DEFINER`. Hoje as policies
     existem e a Fase 0 de código (`TenantTx`) está concluída, mas o runtime
     conecta como superuser/`BYPASSRLS` — o isolamento efetivo é o filtro
     aplicacional `WHERE organization_id`. Decisão Tier 4/SE.
  2. **Fiação IdP→tenant** no callback OIDC: `organizations.idp_org_id`
     existe no schema/repositório; em `flora-api/src` só o `INSERT` do
     bootstrap o referencia — nenhuma leitura no callback. IdP real
     (Zitadel) só exercitado via mock (`[NV]` externo).
  3. **DMs**: substancialmente completas neste checkout — REST 1:1, UI
     `/dms` com realtime WS, não-lidos, edição/exclusão, anexos
     upload/download, presença online/offline e catch-up/load-older
     (ciclos 184/208/212; suplantam o "DMs parcial" da auditoria de 02/dez).
     Resta a prova: leg DB `dms` (24) e E2E autenticado não foram
     reexecutados nesta base (ver item 5).
  4. **Resíduos de robustez**: quota agregada concorrente, consistência
     purge storage↔DB, replay WS além do catch-up, hub multi-nó
     autoritativo e convite por e-mail (UI morta removida no ciclo 051;
     nenhum endpoint de convite).
  5. **Verificação operacional e release**: carga/OOM em 2 vCPU/4 GB, E2E
     autenticado em staging/produção com IdP real, exporter OTLP, e release
     real (tag `vX.Y.Z` em lockstep nos 6 manifestos; hoje `0.39.0`, sem
     tags/releases) — ato humano/SWE.
- **P1 inalterado (~25% dos itens):** documentos/notas completos além do
  CRUD de notas atual, permissões finas/compartilhamento, import/export
  amplo, digest/e-mail opcional, observabilidade real (OTLP).
- **P2 inalterado/adiado por decisão:** cliente de e-mail completo,
  calls/transcrição, CRM/databases, canvas, agentes/IA, integrações
  profundas e paridade Macro; Tauri/desktop/mobile deferido por ADR-0002
  (reentrada exige novo ADR com 4 gates — não é "nunca", é "não no Seed").
- **`[NV]`** Alcance real do ciclo 231/SECURITY DEFINER no remoto (só
  subjects vistos), contratos DB/E2E/carga nesta base local e Forgejo além
  do mirror.
- **Correção 2026-12-12 (cargo):** `cargo test --workspace` fresco nesta
  base = **208 passed / 169 ignored (13 suites)** `[EV]`; contratos DB
  (156 em floors) seguem não executados localmente sem PG.

## Estado verificado — 2026-12-13 (base consolidada; append-only)

- **`[EV]`** Base `dev@a826f7c34a` sincronizada com o remoto (`main@4730f5ac3f`
  via PR #856 do SWE; consolidação via PR #857), árvore limpa, 0 PRs abertos,
  0 tags/releases, versão `0.39.0`. Specs 194 (até `213-secdef-prep`), pisos
  DB 15 legs/**167**, 24 migrações. CI verde em `dev`/`main`; produção
  `check_endpoints.py` `ok=true` reexecutado hoje.
- **O que já não bloqueia (feito em código nas specs 209/211/213, nesta base):**
  fiação `idp_org_id` no callback (claim configurável + membership no DB) e
  funções `SECURITY DEFINER` pré-tenant com bootstrap de grants — restam as
  ativações operacionais (abaixo), não a implementação.
- **Falta para a etapa SEED estar completa, total e definitivamente
  implementada (checklist de fechamento):**
  1. **Ativação RLS em runtime** (decisão B2 do SWE registrada 2026-12-12):
     bootstrap secdef + pool `flora_app NOBYPASSRLS` em staging, canary,
     então produção. Até lá o isolamento efetivo é aplicacional.
  2. **Prova com IdP real** (B4 decidida: Zitadel de staging dedicado):
     provisionar issuer/client/redirect e exercitar callback+claim ponta a
     ponta; hoje só mock `[EV]`.
  3. **Carga/OOM reais em 2 vCPU/4 GB** (B7 decidida): usar o harness
     fail-closed da spec 210 num host Seed-class com gerador off-box;
     a execução real segue `[NV]`.
  4. **Verificação operacional final no head definitivo:** contratos DB
     (**167**) e E2E autenticado reexecutados (hoje o verde é o do CI
     remoto por PR `[EV gh]`, não reexecução local nesta base).
  5. **Resíduos de robustez:** quota agregada concorrente, consistência
     purge storage↔DB, replay WS além do catch-up, hub multi-nó autoritativo.
  6. **Release real:** tag `v0.39.0` sobre a `main` (B6 decidida; ato SWE) —
     o `release.yml` exige lockstep dos 6 manifestos + SBOM.
  7. **Higiene/decisões registradas:** envs de bootstrap fora do Coolify
     (B5 decidida) e janela do agregador `if: always()` após B1+B2
     (B1 já executada; B3 agendada).
- **P1:** import/export avançou (specs 190/198–199/204–206: export de
  workspace e importação de tarefas); restam documentos completos além das
  notas, permissões finas/compartilhamento amplo, digest/e-mail e OTLP real.
- **P2 inalterado/adiado por decisão** (e-mail completo, calls, CRM, canvas,
  IA/agentes, integrações profundas, paridade Macro; Tauri/mobile ADR-0002).
- **`[NV]`** Carga real, IdP externo, reexecução local dos 167 contratos DB
  e do E2E autenticado nesta base, Forgejo além do mirror.
- **Correção 2026-12-13 (contratos DB):** ver
  `.specify/validations/214-db-contracts-rerun/evidence.md` — os 167 contratos
  DB foram reexecutados localmente em PG 18.7 descartável (15/15 legs nos
  pisos, 0 falhas), fechando a metade DB do item (4); E2E autenticado segue `[NV]`.
- **Correção 2026-12-13 (quota concorrente, spec 216):** o resíduo "quota
  concorrente" do item (5) está **implementado e provado** — advisory locks
  ordenados org→workspace na tx de quota (`create_with_quota_on`) e o contrato
  `db_quota_concurrent_uploads_serialize` (4 uploads simultâneos de 6B contra
  quota 10, ×3 rodadas: exatamente um 201, três 413, um blob, zero `.tmp`)
  verde no PG descartável (leg `files` 10/10, oráculo 169). Seguem abertos
  neste item: consistência purge↔DB, replay WS além do catch-up e hub
  multi-nó autoritativo.

## Estado verificado — 2026-12-13 (pós-214/215/216; append-only)

- **`[EV]`** Base `dev@770e74e450` sincronizada; `main@4730f5ac3f` contém o
  código até o PR #856 (specs 214/215/216 estão em `dev`, ainda não promovidas).
  Árvore limpa, 0 PRs abertos, sem tags/releases, versão `0.39.0`. Contagens:
  specs 197 (máx. `216-quota-concurrency-proof`), assessments 187,
  validations 233, releases 207, bugs 13, migrações **25**, pisos DB 15/**169**.
- **`[EV]`** CI: heads de `dev`/`main` anteriores verdes; no head `770e74e`
  os runs de Rust CI/deploys de staging estavam em andamento na leitura
  (frontend/mirror já SUCCESS). Produção `check_endpoints.py` `ok=true`
  reexecutado hoje (7 probes 200) — rodando o código da `main`.
- **Specs 214–216 entregues:** ativação RLS em código (pool de migração
  separado + probe de 11 funções secdef + escritas de sessão/senha
  FORCE-safe, com ensaio verde em PG descartável sob `flora_app`); cache de
  build nos deploys (registry `:buildcache` ×4 workflows + mounts BuildKit,
  prova local API 14m48s→8,5s e web 10m43s→15s em rebuild) + tabela de
  auditoria pull-only no runbook (NC-3 segue `[NV]` até o operador preencher);
  prova de quota concorrente (acima).
- **Falta para o SEED estar completa, total e definitivamente implementada:**
  1. **Flip operacional da RLS** (B2): aplicar bootstrap + envs `flora_app`/
     `MIGRATION_URL` em staging, canary, produção — código pronto (214),
     ato do SWE.
  2. **IdP real** (B4): Zitadel de staging provisionado pelo SWE e exercício
     do callback ponta a ponta; hoje só mock.
  3. **Carga/OOM reais** em host Seed-class com gerador off-box (spec 210):
     harness pronto, execução `[NV]` por capacidade.
  4. **Resíduos de robustez:** purge↔DB, replay WS além do catch-up, hub
     multi-nó autoritativo, inventário de leituras pool-diretas pré-flip.
  5. **Release:** tag `v0.39.0` (ou a versão que o SWE decidir com a 214/215/216
     já em `dev`) sobre a `main`.
  6. **Higiene/decisões:** envs de bootstrap fora do Coolify (B5), janela do
     agregador `if: always()` após B1+B2 (B3), auditoria pull-only preenchida
     (NC-3) e reconfiguração dos apps Git-source se confirmada (215), pin de
     cache no validador de deploy (#874).


## Estado verificado — 2026-12-13 (pós-214–221 + promoção #903; append-only)

- **`[EV]`** `dev@e3448bc119` limpo; `main@5ae02468a3` contém bump `0.40.0`
  + specs 217/218 (promoção #903 do SWE, 2026-12-13T13:54:53Z); 0 PRs
  abertos; 0 tags/releases; versão `0.40.0`; specs 201, migrações 26,
  pisos 15/**170** (oráculo PASS hoje). Produção `ok=true` (7×200) e
  primeiro Release Prep real SUCCESS sugerindo `v0.40.0`.
- **Checklist SEED — estado por item:**
  1. **Flip RLS:** código completo e provado em ensaio (214 secdef sessão/
     senha + 220 remoção pool-direct morto + 221 bootstrap/status/startup
     secdef, probe 14). Falta o ato operacional do SWE: bootstrap + envs
     `flora_app`/`MIGRATION_URL` em staging com canary, depois produção.
  2. **IdP real:** fiação pronta (209/211); provedor Zitadel ainda não
     provisionado pelo SWE — callback real `[NV]`.
  3. **Carga/OOM:** gerador manual via Actions pronto (217) sobre o harness
     da 210; execução real `[NV]` (atestação de caps + secret do SWE).
  4. **Verificação final:** legs DB reexecutadas localmente por ciclo
     (auth 34/34 e bootstrap 13/13 em 2026-12-13, entre outras) e E2E
     autenticado verde no CI (`e2e-browser`) nos heads recentes; venue
     local de E2E segue `[NV]` (travamentos registrados na spec 217/evidence).
  5. **Resíduos de robustez:** fechados — quota concorrente (216),
     pool-direct de sessões (220), bootstrap FORCE-safe (221). Abertos —
     consistência purge↔DB, replay WS além do catch-up, hub multi-nó.
  6. **Release:** bump `0.40.0` mergeado e promovido; release-prep automático
     operante em produção. Falta a tag `v0.40.0` (ato do SWE) para o primeiro
     GitHub Release + SBOM reais.
  7. **Higiene/decisões:** envs de bootstrap fora do Coolify (B5, SWE),
     agregador `if: always()` pós-flip (B3), auditoria pull-only NC-3
     (operador) — todos pendentes de atos externos, sem mudança de código.
- **Leitura do todo:** o SEED está implementado no código; o que falta é
  prova operacional (flip, IdP real, carga, tag) e três resíduos de robustez.
  P1/P2 inalterados (notas completas, e-mail, calls, CRM, IA, Tauri — fora
  do Seed por decisão registrada).

## Estado verificado — 2026-12-13 noite (pós-#933 e incidente da tag; append-only)

- **`[EV]`** `main` contém o lote 220–224 em produção (promoção #933 do SWE;
  deploys + probes `ok=true` verificados). `dev@bcc88dd777` limpo; fix do
  SBOM em revisão no PR #934 à época desta nota. Zero tags/releases no remoto.
- **Incidente da primeira tag (2026-12-13):** `v0.40.0` empurrada sob
  autorização; `release.yml` falhou na geração do SBOM (incompatibilidade
  `--describe`/`--override-filename` no cargo-cyclonedx 0.5.10 pinado,
  nunca exercitado desde a preparação no ciclo 031). Sem draft/release
  criado; tag removida. Fix em #934 (SBOM do crate `flora-api`, provado
  localmente com a tool pinada); recriação da tag após promoção do fix.
- **Checklist SEED — estado:**
  1. Flip RLS: código completo (214/220/221); ato operacional pendente.
  2. IdP real: fiação pronta; provedor não provisionado.
  3. Carga real: gerador pronto (217); execução `[NV]` (caps+secret).
  4. Verificação: contínua por PR (tríades) + legs reexecutadas por ciclo.
  5. Resíduos de robustez: **fechados** (quota 216, pool-direct 220,
     bootstrap 221, purge 222, replay 223, hub multi-nó 224 — todos em
     produção via #933).
  6. Release: bump promovido; **tag pendente do fix #934** (promoção +
     recriação) para o primeiro release+SBOM reais.
  7. Higiene: NC-3/B5/B3 pendentes de atos do SWE (pós-flip no caso B3).

## Estado verificado — 2026-12-14 (spec 225; append-only)

- **`[EV]`** Spec **225** (landing host-split) em `dev` via PR #941 (tríade
  completa, ACR CORRECT em 3 rodadas). Comportamento só vai ao ar com a
  promoção `dev→main` (ato do SWE, PR escalado neste ciclo) + deploy.
- **Checklist SEED — delta:**
  8. Landing pública: código pronto (225); falta o ato do operador — DNS de
     `flora.mdmv.com.br` ao host Coolify + domínio adicional no app Flora Web
     (NC-1 `[NV]`; o nome não resolvia em 2026-12-13).
  Itens 1–3 e 6–7 inalterados desde a nota de 2026-12-13 noite (flip, IdP,
  carga, tag já publicada e imutabilidade ligada na sessão anterior, NC-3/B5).
- **`[EV]` (2026-12-14 tarde)** Harness de carga corrigido (bug
  `load-harness-vu-sizing`): pool de VUs pré-alocado no cap; `dropped=0` nos
  runs positivos e 133 no controle negativo faminto (thresholds intactos).
  Item 3 segue `[NV]` como validação: restam a atestação de caps do SWE e a
  estabilidade do host de staging (p95 oscilou 200→983ms no mesmo dia).
- **`[EV]` (2026-12-14 noite)** Preflight de token no harness de carga
  (bug `load-token-preflight`): token inválido/expirado recusa com exit 2
  antes de gerar carga (provado por stub local + dispatches). `#950`
  (spec 226) mergeada pelo SWE; INBOX #495 dispositionado `blocked_tier4`
  pela Autonoma (itens 2–6 não executados por ela). Itens 1–3 e 6–8 seguem
  pendentes de atos humanos/SWE como registrados.

## Estado verificado — 2026-12-14 ~18:45Z (auditoria de estado; append-only)

- **`[EV]`** Promoção #953 mergeada pelo SWE às 18:42:41Z (`main@401bc4c88da4`);
  `dev@249fdccf753a` limpo, 0 PRs abertos, CI obrigatório verde no head da
  promoção (`CI`/`Mirror` SUCCESS; `Rust CI` ainda em curso `[NV]`). Release
  `v0.40.0` publicada, tag imutável habilitada no repositório.
- **`[EV]`** Spec 225 em produção: raiz `302 → /login` em prod e staging, health
  200. `flora.mdmv.com.br` ainda não resolve (DNS/Traefik pendentes).
- **Checklist SEED — inventário final desta auditoria:**
  1. **Flip RLS:** código pronto e ensaiado (214/220/221, probe 14); **falta o
     ato humano** no Coolify (papéis + `DATABASE_URL flora_app` +
     `MIGRATION_URL`), staging primeiro com canary, produção só depois.
  2. **IdP real:** fiação pronta (209/211), Zitadel não provisionado; callback
     real `[NV]`.
  3. **Carga/OOM:** harness pronto e endurecido (spec 217 + bugs de VU e de
     preflight de token); validação 2vCPU/4GB `[NV]` — faltam caps atestados
     (`docker stats`) e host estável (p95 200→983ms no mesmo dia).
  4. **Verificação final:** legs DB reexecutadas por ciclo (170 pisos / 15
     legs, oráculo PASS) + E2E autenticado verde no CI; canary autenticado nos
     dois ambientes executado na janela de zero/bootstrapped `[EV]`.
  5. **Resíduos de robustez:** fechados (216, 220–224, purge 222, replay 223,
     hub 224); janitor de retenção/domain events seguem sem consumidor
     nomeado — fora do Seed por decisão registrada.
  6. **Release:** `v0.40.0` publicada (SBOM conferido, imutabilidade ligada);
     próxima tag depende de promoção futura — ato humano.
  7. **Higiene:** NC-3, B5, B3 — atos humanos; INBOX #495 à Autonoma foi
     dispositionado `blocked_tier4` por ela (nenhum item 2–6 executado por
     agente; fila permanece com o SWE/operador).
  8. **Landing pública:** código em produção (302 interno); DNS/domínio
     `flora.mdmv.com.br` pendente (ato humano no Cloudflare/Coolify).
- **Leitura `[INF]`:** percentual herdado (Seed ~94–96%, fases 8/13 ≈ 62%, P0
  ~90–95%, P1 ~25–30%, P2 0%) sem recontagem item a item. O que "falta" é
  predominantemente prova/operacional, não implementação; por isso o Seed só
  é "total e definitivamente implementado" após os 7 atos acima com evidência
  `[EV]` de canary/carga e a configuração de proteção do agregador (B3).

> **Correção append-only (2026-12-14 ~18:55Z, ACR PR #954):** a linha acima
> ("CI obrigatório verde no head da promoção") foi redigida no instante da
> auditoria, quando `CI`/`Mirror` já haviam concluído SUCCESS mas `Rust CI`
> ainda estava `in_progress` — portanto a afirmação completa não era `[EV]` naquele
> momento. Leitura correta: `CI`/`Mirror` SUCCESS e gates de Rust
> `in_progress` `[NV]` até a conclusão observada (Rust CI concluiu
> `completed/success` às ~18:50Z; os dois deploys seguem `in_progress` `[NV]`
> nesta correção). Nada é reescrito: esta entrada corrige o rótulo da linha
> anterior conforme a regra de evidência append-only.

## Estado verificado — 2026-12-14 ~19:40Z (janela operacional Seed; append-only)

- **`[EV]`** Checklist SEED: **item 5 (B5) e item 8 (DNS/domínio) FECHADOS** por execução direta com tokens do cofre (valores nunca lidos/impressos): envs de bootstrap removidas do Flora Web produção; `flora.mdmv.com.br` criado e servindo a landing 200; raiz qzz.io 302 → /login. Evidência: `.specify/validations/237-seed-ops-window/evidence.md`.
- **Itens 1 (flip RLS), 2 (IdP), 3 (carga [EV]), 6 (NC-3) e 7 (B3) seguem abertos** por bloqueio físico/credencial (sem exec de DB/host, sem credencial Zitadel, sem `docker stats`, pull GHCR `denied`) — não por falta de autorização. Comandos/passos exatos no evidence para execução pelo SWE no host/painel. B3 depende do flip+canário (Q7).

> **Correção append-only (2026-12-14 ~20:00Z, ACR PR #957):** o parágrafo acima
> numerou os atos como "item 5 (B5)", "6 (NC-3)", "7 (B3)" e "8 (DNS)" por
> engano. No inventário de 8 itens deste arquivo, B5/NC-3/B3 pertencem ao
> **item 7 (Higiência)** e DNS/domínio ao **item 8 (Landing pública)**; o item 5
> é "Resíduos de robustez" e o 6 é "Release", inalterados. A disposição
> substancial não muda: fechados = **B5 (item 7) + DNS/domínio (item 8)**;
> abertos = flip (item 1), IdP (item 2), carga [EV] (item 3), NC-3/B3 (item 7).

## Estado verificado — 2026-12-14 ~21:00Z (flip RLS; append-only)

- **`[EV]`** Item 1 (flip RLS) **FECHADO** nos dois ambientes, com canary autenticado verde sob FORCE RLS — ver `.specify/validations/239-rls-flip/evidence.md`. Itens 4 (B5) e 8 (DNS/domínio) já fechados. Item 7 (NC-3, B3): NC-3 depende do painel do Coolify (API rejeita troca de build_pack/registry); B3 agora tem pré-condição satisfeita. Itens 2 (IdP Zitadel) e 3 (carga `[EV]`) seguem sem credencial/atestacao de caps no host.

## Estado verificado — 2026-12-14 ~21:10Z (auditoria pós-flip; append-only)

- **`[EV]`** Checklist SEED agora com **3 de 7 atos fechados**: item 1 (flip RLS nos dois ambientes, canary verde — `.specify/validations/239-rls-flip/evidence.md`), item 7/B5 (envs de bootstrap removidas) e item 8 (domínio público `flora.mdmv.com.br` servindo a landing, CTAs absolutos; raiz qzz.io 302).
- **`[EV]`** Ambos os ambientes `running:healthy`, health ok, limites 4g/2 CPU aplicados; apps ainda Git-source (NC-3 não executável pela API).
- **Faltam `[NV]`/atos humanos:** item 2 (Zitadel: nenhuma credencial no cofre), item 3 (carga `[EV]`: faltam `docker stats` + host estável), item 6 (NC-3: troca de fonte só no painel do Coolify, após validar pull GHCR), item 7/B3 (agregador `if: always()` + troca do contexto required — pré-condição satisfeita). Item 7/NC-3 e B3 pertencem ao item 7 do inventário; a grafia "Higiência" em correção anterior é typo de "Higiene" `[INF]`.
- **`[EV]`** Único PR aberto #962 (promoção do registro do flip) está UNSTABLE apenas por check advisory de deploy (timeout de webhook); todos os required PASS. Nenhum gate foi enfraquecido.

> **Correção append-only (2026-12-14 ~21:30Z, ACR PR #963 r1):** duas
> inconsistências de numeração neste apêndice foram apontadas: (1) "item 6
> (NC-3)" — no inventário canônico de 8 itens deste arquivo, o item 6 é
> **Release**; NC-3, B5 e B3 pertencem ao **item 7 (Higiene)**. (2) a leitura
> "3 de 7 atos" usa a enumeração operacional de 7 atos (flip, B5, DNS, NC-3,
> IdP, carga, B3), distinta da numeração do checklist — fechados nessa
> enumeração: flip + B5 + DNS. Nenhum estado factual muda: itens 2 (IdP), 3
> (carga [EV]) e 7 (NC-3, B3) seguem abertos; 1, 7-parcial (B5) e 8 fechados.
## Estado verificado — 2026-12-14 ~22:00Z (B3 código; append-only)

- **`[EV]`** Item 7/B3: metade de código pronta (spec 227 em revisão) — agregadores e validadores verdes localmente; a troca dos contextos required para `[ci-gate, rust-gate]` permanece como janela posterior ao merge + prova em canário, com dry-run arquivado. Não confundir com B3 fechado.

## Estado verificado — 2026-12-14 ~22:55Z (janela B3; append-only)

- **`[EV]`** Item 7/B3 **FECHADO**: proteção agora exige `[ci-gate, rust-gate]` em dev e main (apply 49413351299; auditoria remota 49413432067 PASS nos dois). Checklist Seed: **4 de 7 atos fechados** (flip RLS, B5, DNS/domínio, B3). Abertos: item 2 (Zitadel — sem credencial no cofre), item 3 (carga `[EV]` — sem `docker stats`/host estável), item 7/NC-3 (troca de fonte só pelo painel do Coolify).

## Estado verificado — 2026-12-15 (auditoria do operador; append-only)

- **`[EV]` Inventário vivo:** `dev@e1771635b` sincronizado com `github/dev` (sujo só por `AGENTS.md` desta auditoria e `Cargo.lock` pré-existente); `main@7c8f3e9da` (promoção #967); **0 PRs abertos**; release **v0.40.0** publicada (2026-12-13), única tag. Worktrees: principal + 3 `impl/*` limpas e preservadas (1–3 commits únicos, ~1291 atrás de `dev`). Stash vazio. Topologia: `main` **não** é ancestral de `dev` pelo commit de merge #967 — reconciliação `main→dev` antes da próxima promoção.
- **`[EV]` CI/CD hoje:** Rust CI e CI verdes no head de `dev` (runs 49534911172/49534911176); deploys de **produção** verdes na promoção de `main` (2026-12-14T23:32Z). **Staging quebrado:** workflows de deploy API/Web falham hoje no trigger do webhook (`curl (22) HTTP 404`, runs 49534911155/49534911245) — imagem constrói, webhook não. Diagnóstico NC-3 (bug `coolify-inventory-diagnosis`, mergeado): apps já são `dockerimage` com tags `staging`/`production` corretas; os segredos `COOLIFY_*_DEPLOY_WEBHOOK` apontam para UUIDs de apps recriados. Falta **rotacionar os segredos** (ato de painel/cofre) e provar o Pull com um deploy de painel. Ao vivo às 13:01Z: `flora.mdmv.com.br` 200, `flora.mdmv.qzz.io` 302 → `/login`, health/live 200 nas APIs prod/staging, `config.js` de staging já com `apiBaseUrl` correta.
- **`[EV]` Verificação local hoje:** `cargo test --workspace` **222 passed / 0 failed / 181 ignored**; `check_gate_integrity.py` **PASS** (15 legs / 170 pisos); Vitest `server` **176/176**. DB contracts com Postgres/Valkey locais `[NV]` nesta sessão (verdes no CI).
- **IdP:** código pronto (discovery/JWKS/`iss`/`aud`/`exp`/`nonce`, fiação claim→tenant specs 209/211), provedor não provisionado. ADR-0008 emendado hoje (#969): gate 1 do Seed passa a ser **Zitadel Cloud FREE**; falta o operador provisionar instância/app/redirects e depositar `FLORA_OIDC__*` no cofre, com prova de callback ao vivo. Gates 2–4 (passkey, service accounts, HITL/WebAuthn) seguem diferidos.
- **Seed — 4 de 7 atos operacionais fechados** (flip RLS, B5, DNS, B3). Restam **3 atos, nenhum de código**: (1) NC-3 — rotacionar webhooks de staging + deploy de painel; (2) IdP — provisionar Zitadel Cloud FREE + callback `[EV]`; (3) carga `[EV]` — run com `docker stats`/host estável (harness das specs 210/217 pronto, primeiro dispatch real `[NV]`). Resíduos de produto fora dos atos: edição/exclusão/anexos em DM, convite/e-mail transacional, exporter OTLP (P1), prova multi-réplica em produção (spec 224 `[NV]`). Progresso `[INF]` inalterado: Seed ~94–96%, fases 8/13 (~62%), P0 ~90–95%, P1 ~25–30%, P2 ~0%.

## Estado verificado — 2026-12-16 (auditoria de estado; append-only)

- **`[EV]` Inventário vivo:** `dev@da5eca9a6` = `github/dev` (0 à frente/atrás); `main` local ausente, `github/main@9a3e722ef` (promoção #979) e **ancestral de `dev`** após a reconciliação #989. **0 PRs abertos**; release **v0.40.0** segue a única tag. Worktrees: principal + 3 `impl/*` preservadas; stash vazio. Sujo: `AGENTS.md` (esta auditoria), `Cargo.lock` (sqlx 0.9.1), `OBJETIVO.md`/`ROADMAP.md` (apêndices de 2026-12-15 ainda não commitados) e `.specify/assessments/settings-create-org-workspace/` (untracked).
- **`[EV]` CI/CD hoje:** Rust CI, CI e Mirror verdes no head de `dev` (runs 49884013511/49884013508/49884013509). Os **quatro** deploys Coolify (API/Web, produção e staging) falham no passo de disparo do webhook (exit 22; HTTP 404 dos UUIDs antigos, conforme runbook) nos pushes de 2026-12-16 (#979 em `main` e #990 em `dev`) — a imagem builda e publica OK. Causa: apps recriados como Docker Image; os segredos `COOLIFY_*_DEPLOY_WEBHOOK` ainda embutem UUIDs antigos. Atualização de containers é feita por **Redeploy no painel** até a rotação.
- **`[EV]` Runtime ao vivo (2026-12-16):** landing `flora.mdmv.com.br` 200; web prod `/login` 200; API prod `flora-api.mdmv.qzz.io` health/live e ready 200; staging API health/live 200; staging web `/login` 200. Ambientes saudáveis; o que falha é o gatilho de deploy, não o serviço.
- **`[EV]` Gate local hoje:** `check_gate_integrity.py` PASS — 15 legs / **172** pisos (o 170 registrado em 2026-12-15 está desatualizado; o oráculo é dinâmico).
- **Seed — 3 atos operacionais restantes (nenhum de código):** (1) rotacionar os quatro webhooks + provar deploy de painel; (2) IdP Zitadel Cloud FREE provisionado + callback `[EV]`; (3) carga `[EV]` com `docker stats`/host estável. Resíduos de produto fora dos atos: edição/exclusão/anexos em DM, convite/e-mail transacional, exporter OTLP (P1), prova multi-réplica em produção. Progresso `[INF]` inalterado: Seed ~94–96%, fases 8/13 (~62%), P0 ~90–95%, P1 ~25–30%, P2 ~0%.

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

- `[EV]` Fecha o follow-up de RBAC least-privilege da tela de jobs da fábrica: `factory:read` (ou `*`) vira a permissão exigida; Admin existente recebe backfill idempotente; editor de papéis aceita a nova permissão; `org:admin` isolado é negado com 403.
- `[EV]` Evidência local em `.specify/validations/230-factory-read-permission/`: Rust fmt/clippy/workspace, DB contract RBAC 7/7, Vitest server 39/203, svelte-check 0 erros, build, E2E 2 cenários reais com capturas 1400×900, scripts CI/deny.
- `[NV]` CI/ACR remotos da branch, merge em `dev` e promoção #996 a `main`/deploy (Tier 4 SWE) permanecem não observados; PG de produção ≥18.7 e hub real permanecem follow-ups.

## Estado verificado — 2026-12-28 (deps de segurança Rust)

- `[EV]` Higiene de segurança aplicada: duas crates Rust com advisories de out/nov 2026 atualizadas para as versões corrigidas, sem mudança de API/UI/schema; evidência em `.specify/validations/231-security-deps/`.
- `[NV]` Promoção `dev → main` (#996) e deploy (Tier 4 SWE) e observações de produção seguem não verificadas.

## Estado verificado — 2026-12-28 (bug tasks-page-layout)

- `[EV]` Fecha regressão visual reportada em `/tasks`: painel de criação deixa de dividir espaço com o quadro; 3 colunas cabem no quadro em desktop e o documento não estoura em viewport estreito; comportamento/ids/permissoes preservados e axe sem achados.
- `[NV]` CI/ACR remotos, suíte E2E completa no CI e deploy de produção seguem não observados; PR #996 aguarda ação SWE.

## Estado verificado — 2026-12-28 (spec 231 setup wizard primeira inicialização)

- `[EV]` Operador de instalação vazia passa a ver uma tela de configuração amigável em pt-BR que detecta origem/host, URL base/CORS, capacidades reais (OIDC/storage/busca/tempo real/HITL) e sugere o nome da organização, com snippets copiáveis, revisão e criação pelo mesmo `POST /bootstrap` atômico; e-mail/SMTP/CPaaS dito honestamente como indisponível no Seed 0.1.
- `[NV]` CI/ACR remotos, promoção `#996 dev→main`/deploy (Tier 4 SWE) e teste com leitor de tela/operador real permanecem não verificados.

## Estado verificado — 2026-12-29 (bug e2e-import-json-assignee)

- `[EV]` O job advisory `e2e-browser` deixa de falhar por 429 transitório no import JSON com responsável selecionado: o teste aguarda a janela do limiter e recarrega a lista, preservando toast, visibilidade e asserts SQL (`assignee_id` e `null`); nenhuma mudança de produto.
- `[NV]` CI/ACR remotos, merge em `dev`, promoção `#996` e deploy permanecem não observados neste artefato (Tier 4 SWE).
