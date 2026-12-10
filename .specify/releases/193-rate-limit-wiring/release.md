# Release — 193 (documental 0.37.12 -> 0.38.0)

- `RATE-01` (Seed v0.1 closure): rate limiting deixa de ser um estado inerte.
  `create_router` passa a construir `RateLimiterState::with_optional_valkey`
  com o `ConnectionManager` do `AppState`, então um perfil com Valkey
  (`FLORA_MESSAGING__ENABLED=true`) compartilha contadores entre nós; Seed sem
  Valkey mantém a janela em memória por processo.
- `CORREÇÃO`: o caminho Valkey troca `INCR` + `EXPIRE` separados por um `EVAL`
  atômico que cria o TTL no primeiro hit e repara uma chave sem TTL — elimina o
  risco de bloqueio permanente de um IP por falha parcial.
- `CORREÇÃO`: o fallback em memória ganha um limiar de poda
  (`IN_MEMORY_PRUNE_THRESHOLD = 4096`) que respeita a janela de cada bucket
  (invite 3600s não é evictado por uma requisição de janela 60s); buckets vivos
  nunca são evictados, e o crescimento fica limitado aos IPs recentes distintos.
- `GOVERNANÇA`: ADR-0009 define a topologia (Seed em memória; Sprout/Grove com
  Valkey), o timeout de 100 ms + cooldown de 5 s, e mantém
  `FLORA_APP__TRUSTED_PROXY_HOPS` como pré-condição para confiar em
  `x-forwarded-for`/`x-real-ip`.
- `CI`: nova leg `ratelimit` (`contract::ratelimit::db_`, 3 contratos) no job
  `db-tests` com serviço `valkey/valkey:8-alpine` e fail-closed de `VALKEY_URL`;
  pisos 14 legs / 145 contratos em lockstep (`rust.yml` + `check_gate_integrity.py`).
- Sem migração, sem mudança de schema, sem alteração de limites/janelas por
  endpoint. Rollback: reverter o merge commit em `dev`.
- Version bump/tag permanecem decisão do SWE; o bump documental é MINOR por
  introduzir a topologia compartilhada opt-in.
- Follow-ups advisory (registrados, fora deste PR; sem bloqueio ACR): métrica
  de modo degradado; teste do wiring em `create_router`; `EVALSHA`; o limiar de
  100 ms pode armar o cooldown de 5 s num Valkey saudável mas lento (gatilho:
  latência p95 acima de 100 ms no perfil Valkey).
