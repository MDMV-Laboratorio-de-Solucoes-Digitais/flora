# Shape - 163

- Novo `flora-api/src/middleware/metrics.rs`: `MetricsState` (Debug + docs), `metrics_middleware` (da_fn + Extension, guard de in-flight com Drop), `render()` pura/testável.
- `middleware/mod.rs`: registra módulo. `routes/mod.rs`: cria o estado a partir de `app_state` (pool + capabilities) e adiciona as layers **depois** do rate limiting (observa inclusive 429).
- `routes/health.rs`: handler passa a receber `Extension<Arc<MetricsState>>` e renderizar; teste existente migra para `render()`.
- Sem campo novo em `AppState` (zero churn nos literais de teste); sem dependência nova.
