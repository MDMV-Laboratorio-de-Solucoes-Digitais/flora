# Spec 210 — Seed load harness

## Objetivo
Transformar o desenho aprovado do 031 (§5.6 + thresholds A1/A2) em artefato executável e fail-closed, sem executar carga real nem tocar produto/gates.

## Requisitos
- FR-001: `scripts/load/k6-flora-load.js` com cenário `constant-arrival-rate` sobre `/health/ready` e `/api/v1/workspaces`, thresholds `http_req_failed<0.01`, `p(95)<300`, `p(99)<1000`, `checks==1`, `discardResponseBodies: true`, sem `sleep()`; token org-scoped via `__ENV.FLORA_LOAD_TOKEN`; defaults rate=5, duration=30s, VUs 5/40 derivados do desenho.
- FR-002: `scripts/load/run-seed-load.sh` recusa (exit ≠ 0, mensagem à stderr, **sem** executar k6) quando: `ALLOW_LOAD≠1`; alvo ausente; alvo em denylist de produção sem `ALLOW_PROD_LOAD=1`; `RATE` fora de 1..50; `DURATION_SECS` fora de 1..300; `MAX_VUS` fora de 1..100; token ausente; `k6` fora do PATH.
- FR-003: O token nunca é impresso/logado; o runner imprime apenas o fingerprint `sha256(token)[:12]`.
- FR-004: Resultado JSON em `scripts/load/results/k6-<UTC timestamp>.json` (diretório gitignored); exit code do k6 propagado (99 = violação de threshold per docs oficiais citadas no 031).
- FR-005: Runbook em `scripts/load/README.md` com pré-condições (alvo 2vCPU/4GB real, caps enforced, gerador off-box), mint de token org-scoped sem eco, interpretação e regra de rotulagem `[NV]` para qualquer corrida fora dessas condições.
- FR-006: Nenhuma mudança em código de produto, workflows, pisos ou checks existentes.

## Não-objetivos
Executar a carga real; instalar k6 no host; soak/breakpoint; promover o harness a check de CI.
