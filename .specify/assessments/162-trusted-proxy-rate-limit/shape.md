# Shape - 162

- `flora-core/src/config/app.rs`: campo + default + `validate()` (cap 8) + testes.
- `flora-api/src/middleware/rate_limit.rs`: `resolve_client_ip(headers, hops, peer) -> IpAddr` pura/testável; estado carrega hops; testes unitários + teste HTTP via `oneshot` com `ConnectInfo`.
- `flora-api/src/routes/mod.rs`: injeta hops da config no `RateLimiterState`.
- `flora-api/src/main.rs`: `into_make_service_with_connect_info::<SocketAddr>()`.
- `flora-api/src/routes/bootstrap.rs`: `extract_client_ip` passa a delegar à resolução compartilhada.
- Docs: `.env.example` (`FLORA_APP__TRUSTED_PROXY_HOPS`), linha de governança no `AGENTS.md`.
