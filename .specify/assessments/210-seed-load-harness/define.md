# Define — 210 seed load harness

## Problema
A validação de carga do Seed (2 vCPU/4 GB) existe só como desenho em markdown de research. Não há script k6 versionado, nem runner com travas: qualquer execução hoje seria ad-hoc, sem caps, sem recusa de alvo de produção e sem thresholds codificados.

## Conceito
Harness executável e fail-closed: `scripts/load/k6-flora-load.js` (extraído do §5.6 do 031 com as correções C2) + `scripts/load/run-seed-load.sh` (exige `ALLOW_LOAD=1`, alvo explícito, recusa hosts de produção sem `ALLOW_PROD_LOAD=1`, caps de taxa/duração/VUs, token só por env com fingerprint, resultados em arquivo gitignored, exit code do k6 repassado) + runbook `scripts/load/README.md`. A corrida real contra um alvo 2vCPU/4GB com gerador off-box continua `[NV]` escalada — este ciclo entrega o instrumento e prova as travas, não a medição.
