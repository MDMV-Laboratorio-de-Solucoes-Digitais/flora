# Test roadmap — 231-security-deps

**Escopo:** bump de patch em duas dependências Rust afetadas por advisories RustSec (28/12/2026) + atualização das isenções `cargo-vet`; sem mudança de código de produto, schema, UI ou configuração de runtime.

**Pré-condições:** worktree `.specify/queue/worktrees/231-security-deps`, base `origin/dev@c164ec74c`, toolchain Rust 1.98.1, `cargo-vet`/`cargo-deny` locais, acesso ao crates.io.

| # | Ação | Esperado | Superfície |
|---|---|---|---|
| 1 | Confirmar advisories nas fontes primárias (rustsec.org) | RUSTSEC-2026-0382 patched >=0.103.16; RUSTSEC-2026-0594 patched >=0.18.3 | web primária |
| 2 | `cargo update -p rustls-webpki -p cookie` | 0.103.15→0.103.17; 0.18.2→0.18.4; lock +10/−10 = 2 crates (versão/checksum) + 6 arestas windows-sys 0.52.0→0.61.2 | Cargo.lock |
| 3 | Atualizar `supply-chain/config.toml` | isenções com as versões novas; `cargo vet --locked` 430 exempted | cargo-vet |
| 4 | `cargo check --locked --workspace` | rc 0 | Rust build |
| 5 | `cargo clippy --workspace --all-targets -- -D warnings` | rc 0 | Rust lint |
| 6 | `cargo test --workspace` | 0 failed (não-DB) | Rust test |
| 7 | `cargo deny check bans licenses sources` | PASS | supply-chain |
| 8 | Scripts CI (path policy, canaries, gate integrity, deploy) | PASS | CLI |
| 9 | CI remoto no head do PR | `rust-gate` (`rust-build`/`db-tests`/`dependency-review`) e `ci-gate` verdes; `supply-chain-vet` advisory | GitHub Actions |

**Rollback:** reverter o commit; restaurar Cargo.lock e config.toml do commit pai; sem migração/estado.
