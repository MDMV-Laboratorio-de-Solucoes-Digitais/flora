# Evidence - 169

Ambiente: worktree `.specify/queue/worktrees/169-dm-attachments`; PostgreSQL 18 descartável em `127.0.0.1:15435` (container `flora169-postgres`); storage em `/tmp/opencode/flora-contract-storage`. Nenhum banco compartilhado foi tocado.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `cargo fmt --all -- --check` | sem diff | PASS | terminal |
| E2 | `cargo clippy --workspace --all-targets -- -D warnings` | sem erros | PASS | terminal |
| E3 | `cargo test --workspace` | 180 passed / 124 ignored (13 suites) | PASS | terminal |
| E4 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` (PG18) | 22 passed / 0 failed (2 novos de anexo) | PASS | terminal |
| E5 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 12 legs / 123 contratos | PASS | terminal |
| E6 | `bun run check` / `bun run lint` / `bun run test:unit -- --run --project server` | 0/0; exit 0; 27 arquivos / 132 testes | PASS | terminal |
| E7 | `e2e-browser` remoto nos dois eventos do PR | pendente | - | - |

## Notas

- Os dois contratos novos cobrem upload/listagem/download com autorização e substituição + limpeza no delete.
- O e2e local não foi reexecutado neste ciclo; o fluxo `/dms` existente é coberto pelo job remoto advisory e não foi alterado.

## Remediação pós-ACR (rodada 1)

A ACR rodada 1 no head `ea325847c` reprovou com **H1**: `db-tests` vermelho na CI. Reprodução local sem `STORAGE_LOCAL_PATH` (condição da CI):

| Passo | Comando / ação | Saída observada | PASS/FAIL |
|---|---|---|---|
| R1 | `cargo test -p flora-tests 'contract::dms::db_dms::db_dm_attachment' -- --ignored` sem `STORAGE_LOCAL_PATH` | `500 I/O error: Permission denied` (2 failed) - `Config::default()` aponta para `/var/flora/storage` | FAIL (reproduzido) |
| R2 | correção: `db_state()` sobrescreve `config.storage.local_path` com um diretório temporário único por execução | - | - |
| R3 | repetição de R1 | `2 passed` | PASS |
| R4 | `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace` | exit 0; 180 passed / 124 ignored | PASS |
| R5 | `check_gate_integrity.py` | PASS, 12 legs / 123 | PASS |
| R6 | frontend `check`/`lint`/unit server | 0/0; exit 0; 132 testes | PASS |

Outros achados tratados: M1 (limite de corpo padrão de 2 MiB do axum desabilitado apenas na rota de upload; o `FileService` aplica `max_upload_bytes`), L1 (download agora transmite via `ReaderStream`, sem bufferizar), L2 (`X-Content-Type-Options: nosniff` + `Cache-Control: no-store`), L3 (âncora no DOM e `revokeObjectURL` assíncrono), L4 (`pendingAttachment` limpo ao trocar de conversa), L5 (input resetado), L7 (plan/shape alinhados). L6 (corrida de órfão em cancelamento/substituição concorrente) permanece como limitação documentada: o storage é escrito antes do update e só é descartado em erro; um disconnect no meio do stream pode deixar um objeto órfão.
