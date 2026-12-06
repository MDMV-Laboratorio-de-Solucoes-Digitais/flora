# Converge - 167

- 2026-12-06: ciclo aberto a partir de `github/dev@fb5723caf` (pós-reconciliação #600). Causa do flake de presença diagnosticada em leitura de código: nenhum resync de presença no reconnect do WS. Implementação em curso.
- 2026-12-06: T001 implementado (resync no catchup); S1 PASS, S2 BLOCKED por DB local compartilhado com sessões impl/* ativas (não mutado; venue = CI remota). Aguardando PR/ACR/CI.
