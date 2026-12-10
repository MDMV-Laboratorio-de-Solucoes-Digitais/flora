# Validate — 193 rate-limit wiring (R4)

- **Slug:** `193-rate-limit-wiring`
- **Head:** `feature/193-rate-limit-wiring` (PR records the exact head SHA)
- **Roadmap:** `.specify/validations/193-rate-limit-wiring/test-roadmap.md`
- **Evidence:** `.specify/validations/193-rate-limit-wiring/evidence.md`

## Veredito

**Aprovado para release** (R4), condicionado ao CI remoto verde no head exato
do PR e à ACR independente — ambos registrados no PR antes do merge em `dev`.

## Requisitos verificados

| ID | Requisito | Evidência |
|---|---|---|
| R-1 | Com Valkey configurado, os limites usam contadores compartilhados e atômicos (`EVAL` INCR+EXPIRE) | contrato `db_redis_rate_limit_denies_after_limit_and_sets_ttl` 3/3 |
| R-2 | Um contador nunca fica sem TTL (sem bloqueio permanente) | script Lua + assert de `TTL` em `(0,60]`; `db_redis_rate_limit_recovers_after_window` |
| R-3 | Sem Valkey, o comportamento Seed (memória por nó) permanece | `RateLimiterState::with_optional_valkey(None, …)`; unit tests existentes 23/23 |
| R-4 | A memória do fallback é podada no limiar, sem evictar buckets vivos | `bucket_cap_prunes_stale_entries` |
| R-5 | Cleanup respeita a janela de cada bucket (invite 3600s não é evictado por janela de 60s) | `cleanup_honours_each_bucket_window` |
| R-6 | Sem `VALKEY_URL` a leg falha fechada | `NOENV_RC=101` |
| R-7 | Gate autoritativo reconhece a nova leg | `gate-integrity: PASS (14 legs / 145)` |
| R-8 | Indisponibilidade do Valkey não adiciona latência ilimitada | `VALKEY_CHECK_TIMEOUT` (100 ms) + `VALKEY_COOLDOWN` (5 s); teste unitário cobre o estado degradado; falha real de socket fica `[NV]` no CI (a leg `ratelimit` exercita o caminho saudável) |

## Riscos residuais

- `[NV]` CI remoto e ACR; `[NV]` smoke da API com Valkey real (passo 10).
- Onze endpoints públicos continuam limitados por classe/IP; a topologia
  (proxies confiáveis) segue dependente de `FLORA_APP__TRUSTED_PROXY_HOPS`,
  documentado no ADR-0009.
