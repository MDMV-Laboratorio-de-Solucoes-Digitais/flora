# Implementation Plan: CI B2 — política de caminhos versionada e rede noturna (CI-177a)

**Branch**: `feature/177-ci-repaginacao-b2` | **Date**: 2026-12-08 | **Spec**: `specs/177-ci-repaginacao-b2/spec.md`

**Input**: especificação de `specs/177-ci-repaginacao-b2/spec.md` e decisão `Veredito: go` de `.specify/assessments/177-ci-repaginacao-b2/decision.md`.

> **Estado**: plano curto de rastreabilidade. A implementação **já existe na worktree** (`git diff` observado nesta data; consolidado no commit `f153bd8a9`, `ci(177): shared versionado, fallback unknown e nightly full`); este plano apenas liga FR/T aos arquivos alterados e registra a verificação. Nada foi reimplementado durante a escrita destes artefatos [EV 2026-12-08].

## Summary

Tornar a seleção de jobs advisory conservadora: conjunto `shared` versionado e espelhado no workflow, fallback `unknown ⇒ full`, filtro `docs`, outputs novos do `changes`, `if:` dos advisory com `schedule`/`shared`/`unknown`, e `schedule` nightly nos dois workflows. Os quatro required checks, proteção, secrets, deploy e cache permanecem intactos; a parte que depende de operador está com DEFER documentado.

## Technical Context

- **Linguagem/versão**: Python 3 stdlib (gate local); GitHub Actions YAML (workflows). Rust 1.98.1 / Svelte 5 permanecem como contexto do produto, não alterados.
- **Dependências**: nenhuma nova dependência; `dorny/paths-filter@v4` já era usado na Fase B1.
- **Armazenamento**: N/A (política em arquivo versionado no repo).
- **Testes**: `python3 scripts/ci/check_ci_path_policy.py`, `python3 scripts/ci/check_gate_integrity.py`, `python3 scripts/ci/check_deploy_workflows.py --self-test`, parse YAML; canários em PR [NV].
- **Plataforma**: GitHub Actions (`pull_request`, `push`, `merge_group`, `schedule`).
- **Restrições**: oráculo autoritativo de merge é `check_gate_integrity.py`; nunca enfraquecer gate, piso, timeout ou proteção para obter verde.

## Constitution Check

- Não há alteração de constituição, gate, piso, timeout, required checks, proteção, secrets, deploy ou cache entre confianças [EV: `git diff` e gate local].
- R1 respeitado: `go` para Fase B2; Tier 4 com DEFER (motivo + gatilho) em `decision.md`.
- Nenhum `paths:` em workflow que gera required check [EV: gate local].
- Complexidade adicional mínima: um arquivo JSON de política e um script stdlib de consistência; sem violação de constituição a justificar.

## Rastreabilidade FR/T → arquivos já alterados

| Arquivo na worktree | Mudança observada [EV] | FR cobertos | T cobertos |
|---------------------|------------------------|-------------|------------|
| `scripts/ci/ci-path-policy.json` (novo) | `version: 1`; `shared` com 10 caminhos; `docs`; `unknown_policy` | FR-002, FR-003, FR-009, FR-010 | T-002, T-009, T-010 |
| `scripts/ci/check_ci_path_policy.py` (novo) | gate stdlib: versão, espelhamento `shared`, `unknown`, `if:` advisory, required inalterados, sem `paths:`, `schedule` nos dois | FR-002…FR-009 | T-002, T-003, T-004, T-006, T-007, T-008, T-009 |
| `.github/workflows/rust.yml` (+50/−2) | `changes` com outputs `shared`/`unknown`; filtros `shared`, `docs`, `unknown` (23 padrões); `if:` de `e2e-browser`/`supply-chain-vet` com `schedule`/`shared`/`unknown`; `schedule` cron `'17 3 * * *'` | FR-001…FR-005, FR-007, FR-010 | T-001…T-005, T-007, T-010 |
| `.github/workflows/ci.yml` (+3) | `schedule` cron `'17 3 * * *'` | FR-007, FR-010 | T-007, T-010 |

## Verification Roadmap

- **Executado nesta data [EV]**: `python3 scripts/ci/check_ci_path_policy.py` → `ci-path-policy: PASS (7 checks)`, exit 0; `python3 scripts/ci/check_deploy_workflows.py --self-test` → PASS; leitura do `git diff` dos dois workflows.
- **Pendente no head do PR [NV]**: `python3 scripts/ci/check_gate_integrity.py`, parse YAML com parser completo, mutação temporária para provar exit 1 do gate de política, canários docs-only/shared/vermelho-plantado, run noturno real e medição p50/runner-min pós-merge.
- **Rollback**: reverter o PR/merge dos quatro arquivos; sem alterar proteção, required, secrets, deploy ou cache.

## Notas de risco

- Filtro `unknown` depende de lista de negações; novos domínios podem escapar — mitigado por `shared` versionado, gate de deriva e nightly [EV: arquivos; efeito [NV]].
- Gate local usa regex/indentação, não parser YAML completo — mutação para provar detecção [NV].
- Cron idêntico nos dois workflows pode sobrepor execuções; custo [NV].
