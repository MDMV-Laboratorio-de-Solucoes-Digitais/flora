# Release — 194 rate-limit degraded-mode metric

- Slug: `194-ratelimit-valkey-fallback-metric`
- SemVer (documental): MINOR — observability capability added; no breaking change, no schema, no config key, no limit change. Tag/bump remain SWE decision.
- Changelog:
  - Adiciona `flora_ratelimit_valkey_fallbacks_total` (counter) ao `/metrics`.
  - Incrementa uma vez por evento de erro/timeout do Valkey no rate limiter (o mesmo ponto que arma o cooldown de 5 s), nunca por request que apenas pula o Valkey durante o cooldown.
  - Fecha o advisory "métrica de modo degradado" do ciclo 193 (`.specify/releases/193-rate-limit-wiring/release.md`).
- Rollback: reverter o merge commit; métrica é aditiva.
- Comunicação: PR body com evidência; nota em `ROADMAP.md`/`STATE.md` no ciclo.

## Verificação
- `cargo test -p flora-api metrics` e `cargo test -p flora-api rate_limit`.
- `python3 scripts/ci/check_gate_integrity.py` (14 legs / 145, inalterado).
