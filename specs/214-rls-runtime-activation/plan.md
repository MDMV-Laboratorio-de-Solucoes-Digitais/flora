# Plan 214 — RLS runtime activation

Base `github/dev@1696b26540` (pós PR #858). Assessment: `.specify/assessments/214-rls-runtime-activation/` (decision `go`).

1. **Config** (`flora-core/src/config/database.rs`): campo `migration_url: Option<String>` (default `None`); `validate()` rejeita `Some("")`; testes unitários do validate (vazio rejeitado; válido aceito) no módulo.
2. **Pool helper** (`flora-core/src/database.rs`): `create_pool_for_url(config, url)` com as mesmas opções; `create_pool` delega usando `postgres_url`.
3. **Startup** (`flora-api/src/main.rs`): substituir `ensure_runtime_role_bypasses_rls` por resolução em três trilhas — (a) `migration_url=Some`: migra no pool dedicado e fecha; (b) sem URL + pool bypass: migra no pool da app (legado); (c) sem URL + não-bypass: bail acionável antes de migrar. Depois, prontidão: bypass ⇒ `warn` legado; não-bypass ⇒ probe de catálogo (7 funções `flora_lookup_*` com owner `flora_secdef` em `public`; contagem != 7 ⇒ fail closed).
4. **Docs operacionais**: cabeçalho de `scripts/db/bootstrap_tenant_roles.sql` (procedimento B2 + rollback, removendo a instrução "do not point the pool at flora_app before that"); bullet de tenant no `AGENTS.md`.
5. **Ensaio (FR-007)**: PG 18 descartável em porta livre; API superuser sobe e faz bootstrap one-shot; `psql` aplica o script com senha local de teste via `-v app_password=...`; restart `flora_app` + `MIGRATION_URL` superuser; fluxos HTTP autenticados; negativo em segundo DB fresco. Evidência em `.specify/validations/214-rls-runtime-activation/evidence.md` (+ roadmap).
6. **Gates/PR**: fmt/clippy/workspace test, oráculo, legs `auth`+`tenant_isolation` no PG descartável; PR com tríade (CI verde no head, evidência, ACR).
