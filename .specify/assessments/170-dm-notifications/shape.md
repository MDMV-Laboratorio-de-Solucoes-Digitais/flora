# Shape - 170

1. Migração aditiva `20261207000002_direct_message_notifications.sql`: drop/recria `notifications_event_type_check` incluindo `DirectMessage`.
2. `NotificationType::DirectMessage` + `Display` + `FromStr`.
3. `maybe_notify_dm` em `routes/dms.rs`: após o commit de `post_message`, abre transação tenant própria e cria a notificação do par; erro só loga (`tracing::warn`).
4. Frontend: label `notifications.type.DirectMessage` e `/dms` nos prefixos seguros.
5. Contrato DB: uma não lida após a 1ª mensagem, ainda uma após a 2ª (dedup), zero para o autor, some ao marcar lidas e reaparece com mensagem nova.
6. Piso `dms` 22 → 23 (124) em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.

Blast radius: rota de DM, enum de notificação, migração do CHECK e UI da central. Rollback: reverter merge.
