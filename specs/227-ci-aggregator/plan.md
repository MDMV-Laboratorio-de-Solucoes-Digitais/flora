# Plan 227 — agregadores CI (B3)

Base `github/dev` fresca. Pré-condição Q7 satisfeita (flip+canário 239).

1. **ci.yml**: job `ci-gate` ao final (`needs: [frontend-build]`, `if: always()`, 1 step via env).
2. **rust.yml**: job `rust-gate` ao final (`needs: [rust-build, db-tests, dependency-review]`, `if: always()`, 1 step via env; dependency-review `skipped` aceito só quando o evento não é PR).
3. **Oráculo**: `REQUIRED` = agregadores; `JOB_CHECKS` cobre os 6 jobs; `ALLOWED_JOB_IF` += agregadores.
4. **Canários**: `REQUIRED_BY_FILE` = agregadores; `WORKER_BY_FILE` mantém workers sob as mesmas regras; allowlist de `if:` += agregadores.
5. **Switch**: workflow dispatch-only dry-run por default; PUT só com `apply=true`, preservando o restante da proteção lida via GET.
6. **Provas**: validators locais (oráculo, canários+self-test, deploy workflows, path policy, YAML) + PR como canário dos agregadores; dispatch dry-run do switch arquivado na evidência.

Rollback do código: reverter o PR (agregadores somem; contextos required atuais intactos). Rollback da janela: PUT de volta com os 4 contextos antigos.
