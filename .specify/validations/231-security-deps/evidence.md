# Evidence — 231-security-deps

**Data:** 2026-12-28 · **Worktree:** `.specify/queue/worktrees/231-security-deps` · **Branch:** `chore/security-deps-20261228` · **Base:** `origin/dev@c164ec74c`.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `curl` em rustsec.org/advisories/RUSTSEC-2026-0382.html e RUSTSEC-2026-0594.html | 0382: `rustls-webpki` patched `>=0.103.16`; 0594: `cookie` patched `>=0.18.3` | PASS `[EV]` |
| 2 | `cargo update -p rustls-webpki -p cookie` | `cookie v0.18.2 -> v0.18.4`; `rustls-webpki v0.103.15 -> v0.103.17`; Cargo.lock +10/−10 (2 crates + 6 arestas windows-sys 0.52.0→0.61.2) | PASS |
| 3 | `cargo vet --locked` | `Vetting Succeeded (430 exempted)` após atualizar isenções em `supply-chain/config.toml` | PASS |
| 4 | `cargo check --locked --workspace` | `Finished dev profile` rc 0 | PASS |
| 5 | `cargo clippy --workspace --all-targets -- -D warnings` | rc 0 (`Finished dev profile in 1m 54s`) | PASS |
| 6 | `cargo test --workspace` | rc 0; flora-tests 43 passed/181 ignored; 0 failed | PASS |
| 7 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok` | PASS |
| 8 | Scripts CI | path policy/canaries/deploy PASS; gate integrity PASS | PASS |
| 9 | ACR independente (head 609f73900, conteúdo 231 idêntico em bc9c0dc84) | veredito APROVADO COM RESSALVAS sem bloqueadores; ressalvas de contagem do lock e `validate.md` endereçadas em commit seguinte | PASS advisory |
| 10 | CI remoto/ACR no head | `[NV]` até observação ao vivo no PR | NV |

**Limites:** advisories de crates não usados/transitivas fora de `Cargo.lock` não são cobertos por este PR; `cargo deny check advisories` não foi executado (depende de rede/DB); o scan OSV do CI é advisory. Não há UI/schema.
