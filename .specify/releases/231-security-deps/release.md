# Release — 231-security-deps

- **Slug:** `231-security-deps`
- **SemVer (documental):** PATCH — bump de patch em dependências transitivas vulneráveis; sem mudança de API/UI/schema.
- **Changelog:**
  - `fix(deps)`: `rustls-webpki` 0.103.15 → 0.103.17 (RUSTSEC-2026-0382 / CVE-2026-111943, aceitação de intermediário distrusted).
  - `fix(deps)`: `cookie` 0.18.2 → 0.18.4 (lock +10/−10: 2 crates + 6 arestas windows-sys 0.52.0→0.61.2) (RUSTSEC-2026-0594 / CVE-2026-140014, reuso de nonce em processos que fazem fork).
  - `chore(supply-chain)`: isenções `cargo-vet` das duas crates alinhadas às versões novas; `cargo vet --locked` 430 exempted.
- **Fora do escopo:** PostgreSQL 18.7, Node 22.24/imagem base, demais crates fora destes advisories.
- **Rollback:** reverter commit (restaura Cargo.lock e `supply-chain/config.toml`); sem migração.
