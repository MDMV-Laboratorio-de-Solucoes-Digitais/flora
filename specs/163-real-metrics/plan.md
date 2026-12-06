# Plan - 163

## Âncora

- Base: `github/dev@2a2cafd7f5`. Autoridade: GitHub Actions + `gh` + `check_gate_integrity.py` (ADR-0003); `main` humano.
- Precedentes: middleware via `Extension` (`rate_limit.rs`, `routes/mod.rs:61-67`), teste `oneshot` (`rate_limit.rs:517-537`), stats do pool sqlx síncronas (`size()`/`num_idle()` via `AppState.db_pool`).

## Desenho

Novo `flora-api/src/middleware/metrics.rs`:

- `MetricsState { requests: [AtomicU64; 30], buckets: [AtomicU64; 5], duration_nanos: AtomicU64, in_flight: AtomicI64, started_at: Instant, pool: Arc<PgPool>, search_enabled: bool, messaging_enabled: bool }`, `Debug` manual ou derive (PgPool é Debug).
- `metrics_middleware(Extension<Arc<MetricsState>>, req, next)`: exclusões `/metrics` e prefixo `/health`; classes de método/status limitadas; guard `InFlightGuard` com Drop decrementando; observa duração em nanos.
- `render(&MetricsState) -> String`: HELP/TYPE uma vez por família; séries zeradas sempre presentes; legados verbatim ao final.
- `routes/mod.rs`: `Arc::new(MetricsState::new(app_state.db_pool.clone(), search.is_some(), messaging.is_some()))` + layers **depois** do rate limiting (ordem de builder: última layer adicionada é a mais externa — metrics fora do rate limiter para observar 429).
- `routes/health.rs`: handler recebe `Extension<Arc<MetricsState>>` e devolve `(200, content-type, render(&m))`; teste legado migra para `render()`.

Sem campo novo em `AppState`, sem dependência nova, sem migration, sem floors de DB alterados.

## Governança

Emenda datada na ADR-0001 (seção nova, sem apagar histórico), atualização pontual de `ROADMAP.md:424` e `OBJETIVO.md:467` (observabilidade parcial → métricas agregadas reais; OTLP diferido).
