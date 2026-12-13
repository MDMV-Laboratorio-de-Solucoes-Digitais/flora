# Tasks 215 — Coolify pull-only guarantee

- [ ] T001 Runbook: tabela de auditoria por app (UUID, fonte, tag/digest, force, credencial GHCR) + instrução de preenchimento; estado `[NV]` explícito enquanto pendente
- [ ] T002 `cache-from`/`cache-to` (registry, `mode=max`) nos 4 workflows de deploy, espelhando `flora`/`flora-web`; validador verde
- [ ] T003 BuildKit cache mounts nos 2 Dockerfiles (cargo registry+target; npm cache), stage final inalterado
- [ ] T004 Prova local de cache: 2 builds consecutivos (API; frontend se viável) com tempos + evidência de reuso
- [ ] T005 Gates (validadores de deploy/gate-proof + oráculo) e evidência versionada
- [ ] T006 PR com tríade (CI verde no head exato, evidência, ACR)
