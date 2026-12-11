# Plan — 197 eventos de auditoria de autenticação

## Arquivos

- `flora-api/src/routes/auth.rs` — motivo interno + eventos `info!` em `password_login`; `revoked_count` nomeado/usado + `was_forced` + evento + campo na resposta em `change_password`.
- `flora-tests/src/contract/auth.rs` — assert de `revoked_sessions == 1` no contrato da spec 193 (parse do corpo 200 da troca).

## Notas

- Sem dependência nova: `tracing` já é usado no arquivo; asserção de log fica por inspeção (o campo na resposta é a prova executável da contagem).
- Piso do leg `auth` não muda (31) — nenhum teste novo, um assert a mais em teste existente.
