# Release — 193 (documental 0.37.12 -> 0.38.0)

- `RATE-01` (Seed v0.1 closure): rate limiting deixa de ser um estado inerte.
  `create_router` passa a construir `RateLimiterState::with_optional_valkey`
  com o `ConnectionManager` do `AppState`, então um perfil com Valkey
  (`FLORA_MESSAGING__ENABLED=true`) compartilha contadores entre nós; Seed sem
  Valkey mantém a janela em memória por processo.
- `CORREÇÃO`: o caminho Valkey troca `INCR` + `EXPIRE` separados por um `EVAL`
  atômico que cria o TTL no primeiro hit e repara uma chave sem TTL — elimina o
  risco de bloqueio permanente de um IP por falha parcial.
- `CORREÇÃO`: o fallback em memória ganha cap de buckets
  (`IN_MEMORY_BUCKET_CAP = 4096`) com poda que respeita a janela de cada bucket
  (invite 3600s não é evictado por uma requisição de janela 60s), evitando
  crescimento ilimitado por IPs únicos.
- `GOVERNANÇA`: ADR-0009 define a topologia (Seed em memória; Sprout/Grove com
  Valkey) e mantém `FLORA_APP__TRUSTED_PROXY_HOPS` como pré-condição para
  confiar em `x-forwarded-for`/`x-real-ip`.
- `CI`: nova leg `ratelimit` (`contract::ratelimit::db_`, 3 contratos) no job
  `db-tests` com serviço `valkey/valkey:8-alpine` e fail-closed de `VALKEY_URL`;
  pisos 14 legs / 145 contratos em lockstep (`rust.yml` + `check_gate_integrity.py`).
- Sem migração, sem mudança de schema, sem alteração de limites/janelas por
  endpoint. Rollback: reverter o merge commit em `dev`.
- Version bump/tag permanecem decisão do SWE; o bump documental é MINOR por
  introduzir a topologia compartilhada opt-in.
