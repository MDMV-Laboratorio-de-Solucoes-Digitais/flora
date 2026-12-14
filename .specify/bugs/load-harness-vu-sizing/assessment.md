# Bug assessment — load harness VU sizing (spec 210/217)

## Current behavior (observed)

Run 49282216411 (2026-12-14, workflow `load-staging.yml`, defaults conservadores rate=5/s, 30s, maxVUs=40) contra staging: **300/300 checks OK**, `http_req_failed=0`, p95=200ms — mas exit 99 por `dropped_iterations=1` (threshold A3 `count==0`), com o drop timestampado no 1º segundo do run (12:06:03.47Z, artifact `k6-20261214T120602Z-2206.json`).

Causa no código (`scripts/load/k6-flora-load.js:32`): `preAllocatedVUs: Math.min(5, MAX_VUS)` fixa só 5 VUs prontas; o cenário `constant-arrival-rate` agenda as primeiras iterações de imediato e, ocupadas as 5, o k6 precisa escalar VUs sob demanda (latência de inicialização do runtime JS) — a iteração agendada nesse intervalo é droppada. Depois que o pool escala, nenhum outro drop ocorre (1 drop em 150 iterações).

## Expected behavior

Com o servidor respondendo dentro dos thresholds (p95/p99/erros), o run deve fechar **exit 0** e rotular o comportamento do harness — sem droppado imputável ao arranque do gerador. O cap `MAX_VUS` do operador continua sendo o teto duro de VUs (wrapper recusa >100).

## Preserved (declarado antes do fix)

- Thresholds da spec 210 **byte-idênticos**: `http_req_failed rate<0.01`, `p(95)<300`, `p(99)<1000`, `checks rate==1`, `http_reqs rate>=RATE*2*0.9`, `dropped_iterations count==0` (A3 intacto — gerador genuinamente saturado continua falhando; ver controle negativo em test.md).
- Arrival rate, duração, endpoints, tags e checks inalterados; nenhuma request a mais é gerada (pré-alocar VU não dispara requests — só deixa o pool pronto).
- Guardrails do wrapper (`run-seed-load.sh`) intocados: caps, denylist de produção, opt-in, token por env.
- Rótulo de evidência: run verde prova comportamento do harness; validação de carga 2vCPU/4GB `[EV]` continua exigindo a atestação de caps pelo SWE (inalterado).

## Fix direction

`preAllocatedVUs: MAX_VUS` — o pool nasce inteiro dentro do cap que o operador já escolheu, eliminando a janela de scale-up. Custo: inicializar até 100 VUs no arranque do gerador (irrelevante num runner off-box; nenhuma carga extra no alvo).
