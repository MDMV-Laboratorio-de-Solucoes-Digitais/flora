# Canário 177 — domínio compartilhado

Arquivo temporário sob `scripts/ci/` para observar o gatilho conservador dos jobs
advisory quando uma mudança toca o conjunto `shared` versionado.

Esperado: `shared=true`; `e2e-browser` e `supply-chain-vet` executam; os quatro
required checks permanecem verdes no head exato deste PR.

Referências: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/689
e https://github.com/dorny/paths-filter
