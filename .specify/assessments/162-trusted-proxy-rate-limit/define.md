# Define - 162

- **Escopo**: config `app.trusted_proxy_hops` (default 0, máx. 8), resolução de IP do cliente hops-aware compartilhada por middleware e bootstrap, remoção da confiança em `x-user-id` no bucket de refresh, peer via `ConnectInfo`.
- **Fora de escopo**: RLS runtime (BF-05, autorização SE), expiração wildcard bootstrap (BF-06, operação), `/metrics` real (C2), anexos em DM (C3), Valkey backend do limiter.
- **Comportamento**: hops=0 ignora headers e usa o peer; hops≥1 usa `entries[len-hops]` do XFF (múltiplos headers somados), fallback `x-real-ip` confiável, depois peer, depois loopback.
