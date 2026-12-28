# Validate — 231-security-deps (R4)

- **Data:** 2026-12-28 · **Status:** APROVADO
- **Escopo:** bump de patch `rustls-webpki` 0.103.15→0.103.17 e `cookie` 0.18.2→0.18.4 + isenções `cargo-vet` alinhadas; sem código/UI/schema.
- **Roteiro/evidência:** `.specify/validations/231-security-deps/{test-roadmap,evidence}.md`

| Critério | Evidência | Resultado |
|---|---|---|
| Advisories primários confirmados | RUSTSEC-2026-0382 patched >=0.103.16; RUSTSEC-2026-0594 patched >=0.18.3 (rustsec.org) | PASS |
| Lock coerente | Cargo.lock: 2 crates novas + 6 arestas `windows-sys 0.52.0→0.61.2`; +10/−10 linhas | PASS |
| Supply chain | `cargo vet --locked` 430 exempted; `cargo deny check bans licenses sources` ok | PASS |
| Rust gates | `cargo check --locked --workspace` rc 0; `cargo clippy --workspace --all-targets -- -D warnings` rc 0; `cargo test --workspace` 0 failed | PASS |
| Scripts CI | path policy, canaries, gate integrity (15 floors/172), deploy workflows PASS | PASS |
| Sem regressão de UI/DB | nenhum arquivo de frontend/migration/seed no diff | PASS |

**R4 APROVADO** para release documental e merge em `dev`. Lacuna `[NV]`: CI remoto no head e observação pós-deploy; ACR independente APROVADO COM RESSALVAS (sem bloqueadores; contagem do lock e `validate.md` corrigidos).
