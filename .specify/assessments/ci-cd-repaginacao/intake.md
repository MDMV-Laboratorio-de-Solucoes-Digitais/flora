# Intake - CI/CD repaginado (flora)

**Data:** 2026-12-08 · **ALVO:** `flora` · **Sessão:** avaliação de proposta (assess), não implementação.
**Proposta do operador:** repaginar o CI/CD do zero, otimizando ao máximo **sem reduzir confiabilidade**:
1. evitar ações/testes desnecessários a cada PR;
2. evitar testes pesados a cada PR (rodar só quando tocam o domínio/área/arquivos correspondentes);
3. evitar ações redundantes ou vacuosas que só somam tempo sem afetar credibilidade;
4. qualquer outra otimização possível.

## Baseline local medido `[EV]` (2026-12-08)

Comando/fonte: `.github/workflows/*.yml`, `gh run list`, `gh api .../branches/dev/protection`.

- **Proteção de `dev`**: 4 required checks (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`), `strict: true` (branch precisa estar atualizada), `enforce_admins: true`, sem force-push/delete. **Sem rulesets e sem merge queue** (`gh api .../rulesets` → `[]`).
- **Disparos duplicados**: `rust.yml` e `ci.yml` têm `on: [push, pull_request]`; o mesmo head de PR roda **duas vezes** (push + PR), e cada merge em `dev` dispara tudo de novo.
- **Custo por PR** (últimos runs): Rust CI ~7–9 min (inclui `db-tests` + `e2e-browser`), CI frontend ~1 min; em paralelo, por push em `dev`: mirror (~1 min) + deploy staging API (~3 min) + deploy staging web (~2 min).
- **`rust.yml`**: um único job `rust-build` (fmt, clippy `--all-targets`, cargo-deny, build, test, gate integrity, deploy-workflow checks) + `db-tests` (13 legs sequenciais de `cargo test`) + `e2e-browser` (advisory) + `supply-chain-vet` (advisory); `dependency-review` só em PR.
- **Sem cache em lugar nenhum**: nenhum `actions/cache`, `Swatinem/rust-cache`, `sccache` ou cache do Bun.
- **Sem nextest**, sem sharding, sem path filters, sem reusable workflows, sem merge queue.
- **Anti-vacuidade**: `db-tests` soma os contadores `passed` por leg e compara com pisos (`run_leg`), e `check_gate_integrity.py` valida dinamicamente os pisos contra `cargo test -- --list`.
- **Gates deploy**: 4 workflows Coolify branch-guarded, validados por `scripts/ci/check_deploy_workflows.py` (com self-test).

## Decomposição da proposta

| ID | Item | Pergunta de avaliação |
|---|---|---|
| P1 | Repaginar do zero | vale manter a topologia atual (2 workflows + deploys) ou reestruturar? |
| P2 | Sem ações desnecessárias por PR | dá para cortar runs duplicados/paths irrelevantes sem perder sinal? |
| P3 | Testes pesados só quando tocam a área | path filters por job são confiáveis o bastante? |
| P4 | Sem redundância/vacuidade | onde há trabalho que não altera credibilidade? |
| P5 | Outras otimizações | cache, nextest, sharding, runners, merge queue, tmpfs… |

## Restrições de governança

- Nunca enfraquecer required check, piso, timeout ou proteção (constituição §VI, ADR-0003).
- Mudanças em required checks/proteção são Tier 4 (autorização do SE); otimizações que preservam o gate podem ser decididas autonomamente.
- Deploy em produção é competência humana.

## Próximas fases

`research` (6 subagentes em background: GitHub Actions, Rust, frontend, Postgres, runners/alternativas, confiabilidade) → `define` → `shape` → `decide` com ADOPT/ADAPT/DEFER/AVOID/REJECT por item.
