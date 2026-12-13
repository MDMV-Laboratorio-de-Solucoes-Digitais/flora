# Tasks 217 — load generator via GitHub Actions

- [x] T001 Workflow `.github/workflows/load-staging.yml` (dispatch-only, inputs com defaults nos caps, runner standard, k6 action, harness inalterado, artifact)
- [x] T002 Seção GitHub Actions no `scripts/load/README.md` (atestação de caps, secret do token, disparo, rótulo)
- [x] T003 Evidência dos caminhos de recusa do harness (4× exit 2: opt-in/token/prod/k6) + YAML parse
- [x] T004 Gates: validadores de deploy/canaries/path-policy + oráculo (170 intacto)
- [ ] T005 PR com tríade (CI verde no head exato, evidência, ACR)
