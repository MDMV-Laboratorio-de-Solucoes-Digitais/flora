# Evidence — 220 pool-direct sessions (2026-12-13)

Roadmap: `test-roadmap.md`. Diff: 4 arquivos, −147/+11 (`traits/repository.rs` −22, `session_repository.rs` −76, `session_service.rs` −44, `contract/auth.rs` −16/+11).

| Step | Observed | Result |
|---|---|---|
| 1 censo pós-remoção | nomes dos removidos: zero em *.rs de sessões (hits restantes são `find_by_id` de outros repositórios e os homônimos funcionais `except_jti`/`_in_tx`) | PASS |
| 2 fmt | `cargo fmt --all -- --check` OK | PASS |
| 3 clippy | `cargo clippy --workspace --all-targets -- -D warnings` rc=0 (avisos de manifest/machete pré-existentes não são do diff) | PASS |
| 4 test não-DB | `cargo test --workspace` rc=0 (somas por crate: 98+54+22+43+… passed, 0 failed) | PASS |
| 5 leg DB auth | PG18 alpine descartável (`--tmpfs /var/lib/postgresql`, 127.0.0.1:55432): `contract::auth::db_` **34 passed; 0 failed** em 91.8s (piso 34), container removido ao fim | PASS |
| 6 oráculo | `gate-integrity: PASS` — 15 legs / 170 pisos intactos | PASS |

Nota de ambiente: a montagem tmpfs `--tmpfs /var/lib/postgresql/data` falha no postgres:18-alpine atual (layout novo de data-dir); a forma correta é `--tmpfs /var/lib/postgresql` — registrado para ciclos futuros.
