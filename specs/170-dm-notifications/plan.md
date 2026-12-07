# Plan - 170

## Backend

1. `flora-core/src/migrations/sql/20261207000002_direct_message_notifications.sql`: recria o CHECK de `notifications.event_type` com `DirectMessage`.
2. `flora-core/src/models/notification.rs`: variante + `Display` + `FromStr`.
3. `flora-api/src/routes/dms.rs`: helper `maybe_notify_dm_peer` chamado após o commit de `post_message`; transação tenant própria; dedup via `PgNotificationRepository::create_in_tx`; erro só loga.

## Frontend

4. `apps/frontend/src/lib/utils/notifications.ts`: label e `/dms` nos prefixos seguros.
5. `apps/frontend/src/lib/i18n/pt-BR.ts`: `notifications.type.DirectMessage`.

## Testes

6. `flora-tests/src/contract/dms.rs`: criação/dedup/autor/leitura; piso `dms` 22 → 23 (124) em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.
7. Gates: fmt/clippy/workspace; dms em PG18; gate; frontend check/lint/unit.

## Riscos

- Migração mexe no CHECK de uma tabela central: recriar exatamente a lista atual + `DirectMessage`; sem backfill.
- Side effect fora da transação: se a notificação falhar, a DM permanece (documentado).
