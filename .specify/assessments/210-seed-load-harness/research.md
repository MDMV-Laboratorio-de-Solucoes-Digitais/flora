# Research — 210 seed load harness

Fonte primária no repo: `docs/research/2026-11-16-031-load-restore-feasibility.md` (verificado em `github/dev@f345e2164d`):

- Script k6 corrigido em §5.6 (`constant-arrival-rate`, `discardResponseBodies: true`, **sem** `sleep(1)` no fim da iteração — correção C2), thresholds A1/A2: `p(95)<300`, `p(99)<1000`, `http_req_failed rate<0.01`, `checks rate==1`; exit 99 em violação de threshold.
- Regras operacionais dos §§5–7: gerador k6 **off-box** (rodar no alvo invalida a medição), alvo real 2 vCPU/4 GB (host atual 8 vCPU/13,6 GiB com swap esgotada **não** valida — NV-5), caps do compose devem estar enforced antes, resultados nunca em `/tmp` neste host (C6: tmpfs 2 GiB), token só em env, nunca ecoado (§5.3, fingerprint sha256).
- Smoke delimitado §5.5 (curl 60 req) é pré-flight, explicitamente **não** fecha o NV.
- Gap atual: nenhum dos comandos está versionado como artefato executável; `scripts/` só tem ci/deploy/db/dev-smoke-session `[EV]`.
