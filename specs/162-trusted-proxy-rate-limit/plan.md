# Plan - 162

## Âncora

- Base: `github/dev@a79c62a116` (autoridade GitHub; `origin`/Forgejo é espelho defasado). Decisão 0.a: gate do ALVO `scripts/ci/check_gate_integrity.py`, CLI `gh`, merge em `dev` autônomo (ADR-0003), `dev→main` humano.
- Arquivos: `flora-core/src/config/app.rs`, `flora-api/src/middleware/rate_limit.rs`, `flora-api/src/routes/mod.rs`, `flora-api/src/routes/bootstrap.rs`, `flora-api/src/main.rs`, `.env.example`, `AGENTS.md`.

## Desenho

Função pura `resolve_client_ip(headers, trusted_hops, peer)` em `rate_limit.rs`, reutilizada pelo bootstrap via `client_ip_from_headers(headers, hops) -> Option<IpAddr>`:

1. hops == 0 → peer (ou `None`; middleware mapeia para loopback).
2. hops ≥ 1 → coleta entries parseáveis de todos os `x-forwarded-for`; se `len >= hops`, cliente = `entries[len - hops]`.
3. Se `x-forwarded-for` totalmente ausente → `x-real-ip` parseável (só com hops ≥ 1); cadeia presente mas curta ou com entry não parseável na janela → peer (fail-closed).
4. Senão → peer / loopback.

`RateLimiterState` ganha campo `trusted_proxy_hops` + builder `with_trusted_proxy_hops`; `routes::create_router` injeta `app_state.config.app.trusted_proxy_hops`. `main.rs` usa `into_make_service_with_connect_info::<SocketAddr>()`.

## Riscos

- Deploy atrás de proxy sem setar hops=1 passa a compartilhar bucket do peer (fail-closed); mitigado pela doc (FR-008) — comportamento pretendido, reversível por env sem redeploy de código além de restart.
- Sem migration, sem dependência nova, sem toque em floors de `rust.yml` (nenhum teste `#[ignore]` novo).
