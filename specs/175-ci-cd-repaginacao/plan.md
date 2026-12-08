# Plan - 175

## Mudanças (Fase A)

1. `.github/workflows/rust.yml`
   - `on: pull_request` + `push: branches [dev, main]` + `merge_group`.
   - `concurrency.cancel-in-progress` só para `pull_request`.
   - `env: CARGO_INCREMENTAL: '0'`.
   - `Swatinem/rust-cache@v2` (shared-key `flora-rust`, `save-if` só `main`) em `rust-build`, `db-tests` e `e2e-browser`.
   - Serviços Postgres com `--tmpfs /var/lib/postgresql` e `POSTGRES_INITDB_ARGS=--no-sync`.
2. `.github/workflows/ci.yml`
   - mesmos triggers/concorrência.
   - `actions/cache@v4` para `~/.bun/install/cache` com chave `bun-<os>-<hash(bun.lock)>`.
   - `bun install --frozen-lockfile`.

## Invariantes preservados

- Os 4 required checks e seus nomes; pisos e filtros; `check_gate_integrity.py` exige `cargo build --workspace` e `cargo test --workspace` (ambos mantidos); deploy workflows intocados.

## Validação

- `check_gate_integrity.py`, `check_deploy_workflows.py` (+ self-test), YAML parse, e o próprio PR como teste ao vivo dos dois eventos.
- Medir duração por job no PR e comparar com o baseline 2026-12-08 (`rust-build` 4m16, `db-tests` 4m40, `e2e-browser` 9m22, frontend ~1m).

## Riscos

- `--tmpfs` no serviço pode conflitar com o entrypoint do postgres:18 (validado pelo `db-tests` do próprio PR; rollback = remover a opção).
- Cache com chave errada: chave inclui lockfile; `save-if` só em main evita poluir de PRs.
- `merge_group` sem fila habilitada é inerte.
