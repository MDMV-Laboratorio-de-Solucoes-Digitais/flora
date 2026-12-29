# Source — eixo `factory-state`

- **Data**: 2026-12-19
- **Responsável**: subagente explore (read-only)
- **Objeto**: `mdmv-dark-factory`
- **Pergunta decisória**: que estado da fábrica existe, onde vive e o que um monitor read-only pode consumir com segurança.
- **Destino das NC**: NC-1 (fonte de dados), NC-2 (derivação das quatro filas).

## Brief

### 1. Estado dos jobs

SQLite `.specify/queue/jobs.db` (+`-wal`/`-shm`; na abertura: 3 jobs `done`,
`hub_flags.halt='0'`, lido com `mode=ro`). Schema em `scripts/runner/job_queue.py`
(`SCHEMA_SQL` l.49–96, `_ensure_columns` l.114–124, `connect()` l.127–135 com WAL
e `busy_timeout=5000`): `jobs` (`status CHECK IN queued|claimed|done|failed|needs_human`,
`attempts/max_attempts/next_run_at/last_error/claimed_run_id/claimed_at/claim_seq`),
`job_journal` (hash-chain `prev_hash/hash/payload`; `verify_journal_chain` l.165),
`job_steps`, `hub_flags(halt)`, `queue_fence(epoch,min_epoch_ms)`. Lease:
`claimed_at` + `DEFAULT_LEASE_TIMEOUT_S=1800` (l.45); reaper `reap_stale_claims`
(l.~325–425) requeue ou `needs_human` (`stale_claim_exhausted`, via `julianday`).
Journal em modo `QUEUE_JOURNAL=shadow|enforce`.

Ledger `.specify/queue/concurrency.jsonl` (append-only, gitignored —
`.gitignore:24`), regra de ownership em `AGENTS.md:67`; campos observados em 2392
entradas: `ts, session_id, branch, worktree, paths_claimed, status,
last_heartbeat, note, session_title, evidence_status, action, preserved_reason,
inherited_from, sha, scope, owner, pr, head, base, merged_sha, merge_commit, who,
manifest`. Schema formal: `PROMPT_CICLO_DE_DESENVOLVIMENTO.md` Anexo A `[NV]`.
Telemetria: `.specify/telemetry/{queue-events,execution-record,journal-relay-2026-12-13}.jsonl`.

### 2. Ciclo de vida

Nasce em `ingress_daemon.py` (webhook HMAC `MDMV_WEBHOOK_SECRET`;
`issues.opened/reopened/labeled` exigem label `dark-factory:eligible`,
`workflow_dispatch`, `check_run.rerequested`; job 048.1.0 validado por
`check_job_schema.py`; `job_key` sha256; enqueue idempotente). Despacho em
`job_dispatch.py`: reap → claim atômico (`BEGIN IMMEDIATE` + fence) →
`micro_harness.run_job` → ack. `job_scope_gate.py` valida token-intent
(allowlist `repository/issue:read|write`, TTL≤900s) como CLI standalone — não é
importado pelo loop. Execução: sandbox (runsc/bwrap) → gate cargo
build/test/clippy `-D warnings` → `deliver_changes` (branch/commit/push/PR via
`fj`) → execution record JSONL; merge continua humano.

Não há "aprovar" na fila: `ack_job` recebe `done|failed|needs_human`; `failed` →
retry com backoff até `max_attempts` → `needs_human`. Arquivamento = estado
terminal na tabela (`completed_at`), consultável por `list`/`status`. Automerge
docs-only: `scripts/automation/docs_merge_controller.py` via `automerge-cron.sh`
(audit `~/.cache/mdmv-automerge-audit.jsonl`).

### 3. PR/CI/ACR/validação/mídia

Não existe fonte única de "aprovado/atenção/pronto". PR/CI são consultados ao
vivo no Forgejo (`build_morning_report._default_pr_probe`, host
`forgejo.mdmv.qzz.io`); snapshot `.specify/queue/branch-protections-2026-12-10.json`.
ACR é pulverizado: `.opencodereview/rule.json`,
`.specify/{assessments,validations,releases}/acr-findings-correction/`,
`.specify/bugs/r2-acr-readiness-empty/`, `specs/204-acr-findings-correction/`.
Validação: `.specify/validations/<slug>/{validate.md,evidence.md,test-roadmap.md}`.
Mídia: outbox `.specify/queue/media-records/outbox` → `docs/reports/`
(`media_outbox.py`). "Pronto" teria de ser derivado de Forgejo + validações/releases.

### 4. Aprovação/escalonamento/fechamento

`needs_human` no reaper/ack/dispatch; `hub_flags.halt=1` bloqueia novos claims;
kill-switch SIGTERM no dispatcher. `docs/governance/cycle-closure-rules.md`
(advisory, `blocking:false`): backlog de fechamento, rótulos `[EV]/[INF]/[NV]`,
diagnóstico time-boxed em 4 blocos, teto GOVERNANÇA 1/5 ciclos, ≥1 incremento
mesclado em `dev` (senão escalonamento humano, limiar 0.5), backlog vazio;
checker `scripts/ci/check_definition_of_done.py`. `docs/governance/agent-policy.md`
(186.1.0): C1 default-deny, C2 aprovação humana externa, C3 segredos fora de
contexto, C4 kill-switch, C5 logs inalteráveis, C6 restauração sem rejeu,
C7 fonte externa. Produção: `scripts/ci/check_production_gate.py` +
`production-gate-hub.policy.json`; deploy Coolify externo; `dev→main` human-gated.

### 5. Relatórios existentes

`scripts/runner/build_morning_report.py` consolida envelope lights-out +
`jobs.db` ro + ledger + execution-record + probes HTTP + PRs Forgejo +
`shadow_digest`; faz secret-scan e grava
`.specify/telemetry/morning-report-<data>.md/.json` (nunca sobrescreve).
`scripts/ci/report_repository_status.py` (JSON filesystem/git, `status.1.0.0`).
`scripts/runner/shadow_digest.py`, `route_spend_report.py`,
`scripts/telemetry/{token_report,cost_report}.py`,
`scripts/ops/factory_health_server.py` (`/status`, `/dashboard`, `/jobs`),
`scripts/automation/weekly-digest-cron.sh`.

### 6. Consumo seguro

Seguros em leitura: `jobs.db` via `file:.specify/queue/jobs.db?mode=ro`
(+`PRAGMA query_only=1`, busy_timeout), `hub_flags`, `concurrency.jsonl`,
`.specify/telemetry/*.jsonl`, `.specify/validations/*/validate.md`,
`.specify/releases/*/release.md`, `docs/reports/`, topo de
`.specify/memory/STATE.md`.

Riscos: WAL exige leitor concorrente curto (nunca apagar/checkpointar
`-wal/-shm`, nunca `VACUUM`); **não reutilizar `job_queue.connect()`** — ele
executa DDL/PRAGMAs de escrita; notas/`last_error`/`preserved_reason` do ledger e
do job podem conter detalhe operacional sensível (o morning report só publica
comprimento) — não despejar cru; nunca ler `.tokens/`,
`.specify/queue/token-rotation.json`, credenciais e `inference.dahl.global/`.
