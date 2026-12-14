# Spec 227 — agregadores CI `if: always()` como contextos required (B3)

Contexto: decisão Q7 (flip+canário verdes antes do B3 — **satisfeita** em 2026-12-14, `.specify/validations/239-rls-flip/`) e desenho deferido em 2026-12-02 (ROADMAP: agregador único exige canários verdes + janela do SWE). Esta spec implementa a metade de código; a troca dos contextos required em si é o passo de janela documentado no plano.

## Objetivo
Um contexto required por workflow (`ci-gate`, `rust-gate`) que falha se e somente se algum job worker obrigatório falhar — substituindo os 4 contextos atuais sem enfraquecer nenhum gate: workers, pisos, canários e oráculo continuam validando cada job.

## Requisitos
- FR-001: `ci.yml` ganha `ci-gate` (`needs: [frontend-build]`, `if: always()`, step único via env que sai 1 se `needs.frontend-build.result != success`).
- FR-002: `rust.yml` ganha `rust-gate` (`needs: [rust-build, db-tests, dependency-review]`, `if: always()`, step único via env: falha se rust-build/db-tests ≠ success, ou se dependency-review ∈ {failure, cancelled} — `skipped` só é aceito fora de PRs, espelhando o `if:` PR-only existente).
- FR-003: `check_gate_integrity.py`: `REQUIRED` passa a ser `{ci-gate: ci.yml, rust-gate: rust.yml}`; validação de jobs (presença, env do db-tests, continue-on-error, job-if) cobre workers **e** agregadores via `JOB_CHECKS`; `ALLOWED_JOB_IF` ganha os agregadores com `if: always()`.
- FR-004: `check_ci_canaries.py`: `REQUIRED_BY_FILE` = agregadores por arquivo; workers seguem validados por `WORKER_BY_FILE` com as mesmas regras (sem `changes`, sem continue-on-error, ifs só os allowlisted); self-test verde.
- FR-005: `branch-protection-switch.yml` (dispatch-only): lê a proteção viva de dev/main, mostra diff de contextos, e **só com `apply=true`** faz PUT preservando todas as demais configurações, trocando os contextos para `[ci-gate, rust-gate]`. Token `FLORA_BRANCH_PROTECTION_TOKEN` só no env do step; dry-run é o default.

## Critérios de aceite
- Oráculo local e canários (+self-test) verdes; YAML válido nos 3 workflows tocados/novos.
- No PR desta spec, `ci-gate` e `rust-gate` aparecem e concluem SUCCESS (canário real dos agregadores antes de qualquer troca de proteção).
- `check_deploy_workflows.py` verde (nenhum contrato de deploy quebrado).
- Troca de proteção: **fora** desta spec de código — janela separada pós-merge, com dry-run do workflow de switch dispatchado e saída arquivada; a promoção dev→main desta spec precede a troca em `main`.

## Não-objetivos
Trocar a proteção neste PR; remover workers; alterar pisos/legs; tocar workflows de deploy.

## Preservado (declarado)
Workers, steps, caches e gate-proofs byte-idênticos; nenhum job ganha `continue-on-error`; nenhum `if:` de job novo além dos dois agregadores documentados; rollback da troca = PUT de volta com os 4 contextos (o workflow faz o diff antes de aplicar).
