# Define - 163

- **Escopo**: `MetricsState` (atômicos std-only) + middleware de contagem agregado (método × classe de status, duração, in-flight) + gauges de pool/capabilities/uptime no `/metrics`, mantendo as duas linhas legadas. Exclusões: `/metrics` (auto-contagem) e `/health*` (probe do Coolify a cada 10 s).
- **Fora de escopo**: labels por rota/workspace/org/IP, crate de métricas, OTLP, auth no endpoint, RSS, gauge de presença WS.
- **Governança**: emenda datada à ADR-0001 + linhas de `ROADMAP.md`/`OBJETIVO.md` no mesmo PR.
