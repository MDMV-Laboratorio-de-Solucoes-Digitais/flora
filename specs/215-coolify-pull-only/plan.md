# Plan 215 — Coolify pull-only guarantee

Base `github/dev@1696b26540` (+ assess 215 na branch). Decision: `.specify/assessments/215-coolify-deploy-optimization/decision.md` (`Verdict: go`).

1. **Auditoria (task zero, lado operador)**: adicionar ao runbook `docs/governance/deploy-coolify-cloudflare.md` a tabela de auditoria por UUID (fonte, tag/digest, `force`, credencial de pull, build-vs-pull observado nos logs) com instrução de preenchimento; enquanto não preenchida, a tabela registra `[NV] — auditoria pendente (NC-3)`. Nenhuma mudança de config do Coolify neste ciclo.
2. **Cache registry nos workflows**: nos `with:` dos quatro `docker-*.yml`, `cache-from: type=registry,ref=ghcr.io/mdmv-laboratorio-de-solucoes-digitais/<repo>:buildcache` e `cache-to: ... ,mode=max` espelhando a imagem de cada workflow (`flora`/`flora-web`). Rodar `check_deploy_workflows.py` para confirmar que nenhum pin é violado.
3. **BuildKit mounts**: `Dockerfile` — `RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/app/target cargo build --release -p flora-api`; `apps/frontend/Dockerfile` — `RUN --mount=type=cache,target=/root/.npm npm ci`. Manter stages finais byte-idênticos no artefato.
4. **Prova local**: `docker buildx build` local (arquitetura do host) do `Dockerfile` da API duas vezes consecutivas; registrar tempos e evidência de cache hit na segunda (sem recompilação). Frontend idem em menor escala, se o tempo permitir; senão, um dos dois com justificativa na evidência.
5. **Gates/PR**: validadores de deploy + self-tests, `check_gate_integrity.py` (inalterado), PR com tríade (CI verde no head, evidência, ACR).
