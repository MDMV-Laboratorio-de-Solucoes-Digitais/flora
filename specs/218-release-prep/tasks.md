# Tasks 218 — release prep automático no merge em main

- [x] T001 `cog.toml` mínimo (tag_prefix `v`, changelog remote do projeto) validado pelo cog local
- [x] T002 Workflow `release-prep.yml` (push main + dispatch, contents:read, cog pinado checksummed, derivação FR-003, changelog FR-004, check FR-005, summary + artifact)
- [x] T003 Simulação local da derivação: bootstrap sem tag + tag temporária local (sugestão dry-run, changelog do intervalo, cog check observado)
- [x] T004 Gates: YAML parse + validadores deploy/canaries/path-policy + oráculo (170 intacto)
- [ ] T005 PR com tríade (CI verde no head exato, evidência, ACR)
