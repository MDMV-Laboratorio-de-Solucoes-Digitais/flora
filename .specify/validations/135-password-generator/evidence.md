# Evidence — 135-password-generator

- **Data:** 2026-12-01 · **PostgreSQL:** 18 (`flora-131-pg18`, `127.0.0.1:15442`, descartável)
- **Gist público com todas as 8 capturas (zero PNGs no Git):** https://gist.github.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706

## Resultados `[EV]`

| Passo | Comando / Ação | Saída observada | Veredito | Captura / Referência |
|---|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::rbac::db::db_' -- --ignored --test-threads=1` | `6 passed; 0 failed` (`7.22s`) | PASS | `task-604` |
| 2 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS ... (93 total)` | PASS | `task-566` |
| 3 | `bun run check && bun run lint && bun run test:unit -- --run --project server && bun run build` | `svelte-check 0/0`, `prettier/eslint 0`, `23 files / 94 tests passed`, build ok | PASS | `task-674` |
| 4 | Captura Bootstrap BEFORE (`01`, `02`) & AFTER (`05`, `06`) | Senha gerada 27 chars visível + status acessível | PASS | [01-light](https://gist.githubusercontent.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706/raw/54385afd4071279c254d02c4dc468886c3eeeb7f/01-before-bootstrap-light.png) · [02-dark](https://gist.githubusercontent.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706/raw/54385afd4071279c254d02c4dc468886c3eeeb7f/02-before-bootstrap-dark.png) · [05-after-light](https://gist.githubusercontent.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706/raw/35323fa60eca0e5809586237e26db104d547a80b/05-after-bootstrap-generated-light.png) · [06-after-dark](https://gist.githubusercontent.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706/raw/3018e707c9e185763cf62a46f8b0164fcb520e07/06-after-bootstrap-generated-dark.png) |
| 5 | `bun run test:e2e` (incl. Passo 11 `Diana Prince`, `password/login` 200 OK, axe WCAG 2.2 AA) + capturas (`03`, `04`, `07`, `08`) | `4 passed (32.2s)`, `18/18` WCAG 2.2 AA `sem achados` | PASS | [03-dark](https://gist.githubusercontent.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706/raw/8f53d5894529c7a59749f688bab274e799dd5522/03-before-settings-members-dark.png) · [04-light](https://gist.githubusercontent.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706/raw/7f9e8e45b8ed91d858aff9c37724c46f63ceeb97/04-before-settings-members-light.png) · [07-after-dark](https://gist.githubusercontent.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706/raw/37c032160a8c5c32709518c75278ca8496445e1b/07-after-settings-create-user-generated-dark.png) · [08-after-light](https://gist.githubusercontent.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706/raw/2d940512aa26c4176bdac7b086ac152417f1e192/08-after-settings-create-user-generated-light.png) |
| 6 | Verificação `curl -s -o /dev/null -w "%{http_code}"` nas 8 `raw_url` | `HTTP 200` em 8/8 URLs | PASS | `ea4a25bcf33d0f407cfa60143f7b7706` |
