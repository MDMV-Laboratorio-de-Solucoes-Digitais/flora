# Flora 🌿

[![CI](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/workflows/rust.yml/badge.svg)](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/workflows/rust.yml)
[![License: AGPL v3](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](https://www.gnu.org/licenses/agpl-3.0)

Flora is a modern corporate suite designed to grow from a single VPS to a distributed infrastructure without changing its technological ecosystem.

Each installation is a **seed**. Each module is a **tree**. Each deployment makes the ecosystem more **fertile**.

## 🌲 Vision

A self-hostable, modular corporate platform built in Rust, aimed at providing organizations with full control over their data and infrastructure.

## 🚀 Scalability Levels

- 🌱 **Seed**: Minimal installation (Flora + PostgreSQL).
- 🌿 **Sprout**: Core collaboration (Seed + Valkey).
- 🌳 **Grove**: Full workspace (Sprout + PGMQ + RustFS + Meilisearch + ZITADEL).
- 🌲 **Forest**: Large organization (Replicated DB, distributed workers, observability, multiple Flora nodes).

## 🗺️ Roadmap

### First Milestone: Flora Seed v0.1
Mechanisms are named after their authoritative Seed backend; optional components are profile-gated.
See [ADR-0001](docs/adr/0001-seed-v01-mechanism-substitutions.md).

- [x] Organizations & Workspaces
- [x] Users & Roles (OIDC — PKCE S256 + verified ID token/JWKS; DB sessions)
- [x] Channels & Messaging (Threads)
- [x] Notifications (in-app Postgres with DB-enforced dedup; PGMQ + Valkey deferred to Sprout/Grove)
- [x] Tasks
- [x] Files (local filesystem with streaming upload/download and SHA-256; RustFS deferred to Grove)
- [x] Search (Postgres FTS with `source: "postgres"`; Meilisearch dormant/non-authoritative)
- [~] Infrastructure: PostgreSQL + SQLx + Docker + CI + `cargo deny` gate enforced; cargo-vet/advisory checks informational (NV: blocking/CODEOWNERS); Coolify deploy webhook secret-gated (NV); `tracing` + `TraceLayer` + static `/metrics` active, OTLP exporter NV
- [x] License: AGPL-3.0-or-later (full text + NOTICE; dependency-audit policy in `deny.toml`)

### Development Phases
- **FASE 0**: Licensing + dependency audit (license complete; `cargo deny` gate enforced in CI — PR #232)
- **FASE 1**: Workspace/Identity
- **FASE 2**: Messaging
- **FASE 3**: Tasks
- **FASE 4**: Files (local storage; RustFS deferred to Grove)
- **FASE 5**: Search (Postgres FTS; Meilisearch deferred and gated)
- **FASE 6**: Notifications (in-app Postgres; PGMQ + Valkey deferred)
- **FASE 7**: Documents
- **FASE 8**: Email
- **FASE 9**: Integrations
- **FASE 10**: AI feature flags
- **FASE 11**: Tauri
- **FASE 12**: Svelte 5 (frontend canônico em `apps/frontend`)

## 🛠️ Development Methodology

1. **Spec-driven development** with GitHub issues.
2. **Value-driven prioritization** (Impact vs. Effort).
3. **Feature branching**: `username/task-description`.
4. **TDD**: Write tests first to meet the "Definition of Done".
5. **Atomic Conventional Commits**: One file per commit (strictly enforced).
6. **Trait-based services**: Use Traits to define functionality; services implement Traits for swappability.
7. **PR-driven**: Merges to `main` require 100% CI approval.
8. **Automated Deploy**: pushes/merges to `dev` deploy staging and to `main` deploy production via GitHub Actions (`workflow_dispatch` is the manual backup). See [deploy runbook](docs/governance/deploy-coolify-cloudflare.md).

## 🖥️ Frontend apps

- **`apps/frontend`**: canonical Flora frontend (SvelteKit + Svelte 5 rewrite, spec 002 / constitution). CI runs in `apps/frontend` (`bun install`, `check`, `lint`, `test:unit`, `build`).
- **`apps/web`**: (removido no ciclo 040) era o cliente `@coparse/web` (SolidJS/Macro-style) importado como referência; **nunca** foi o alvo canônico Svelte 5. O alvo é apenas `apps/frontend`.

## ⚙️ Local Development (CI)

Current repo state (prefer executable config over this list): Rust CI (`.github/workflows/rust.yml`) runs
`cargo fmt --all -- --check`, strict `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo deny check bans licenses sources`, `cargo build`/`cargo test`, the CI path-policy/canary guards, the gate guards
(`scripts/ci/check_gate_integrity.py`, `scripts/ci/check_deploy_workflows.py`), and the DB-gated
contract legs in `db-tests` (floors lockstep in `rust.yml` + `check_gate_integrity.py` — read the
live leg/contract count from the oracle, never hardcode it in docs; the `ratelimit` leg also runs a Valkey service),
and one informational Chromium browser smoke;
frontend CI targets `apps/frontend` (`.github/workflows/ci.yml`). `cargo-deny` config is `deny.toml`;
`cargo-vet` store is versioned (informational gate), and `lefthook`/`cargo-nextest` are absent.
Test-only `expect_used` is explicitly scoped with `#[expect(..., reason = "...")]`, so strict clippy is green.

## ⚖️ License

Flora is licensed under the **GNU Affero General Public License v3.0 (AGPL-3.0)**.
