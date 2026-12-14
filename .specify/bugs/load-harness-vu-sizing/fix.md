# Bug fix — load harness VU sizing

## Change

`scripts/load/k6-flora-load.js`: `preAllocatedVUs: Math.min(5, MAX_VUS)` → `preAllocatedVUs: MAX_VUS`, com comentário citando o run 49282216411. Uma linha de comportamento + comentário; `scripts/load/README.md` ganha o registro do porquê.

## Why this is not gate weakening

- Thresholds A1/A2/A3 byte-idênticos (ver `assessment.md` §Preserved).
- A taxa de chegada oferecida ao alvo é a mesma (`constant-arrival-rate`, `rate`/`duration` do operador dentro dos caps do wrapper); pré-alocar VU não emite request alguma — só elimina a latência de scale-up do gerador no primeiro segundo.
- O teto duro continua sendo o cap `MAX_VUS` escolhido pelo operador (wrapper recusa >100): pool faminto continua falhando `dropped_iterations` — provado pelo controle negativo em `test.md` (133 drops, threshold ✗).

## Result

`dropped_iterations=0` nos 3 runs positivos pós-fix (49322147011, 49322658840, 49322971844), contra o modo de falha original (1 drop = única causa do exit 99). As falhas restantes nesses runs são de métricas do **servidor** (p95/erros sob carga no host de staging) — fora do escopo deste bug, registradas em `test.md` para o SWE; nenhum threshold foi tocado para "passar".
