# Intake - 170

- **Problema [EV]**: uma nova mensagem direta não gera notificação in-app para o par. `post_message` (`flora-api/src/routes/dms.rs`) publica no hub, mas não cria `Notification`; canais notificam resposta de thread (`channels.rs:466`, `maybe_notify_reply`). O par só percebe pela contagem de não lidas na sidebar.
- **Consumidor**: o destinatário da DM (central `/notifications` e badge da sidebar).
- **Evidência**: `notifications.event_type` tem CHECK fixo (`20240818000001_init_schema.sql:117-120`); `NotificationType` não tem variante de DM; `resolveNotificationHref` (`apps/frontend/src/lib/utils/notifications.ts`) nem inclui `/dms` nos prefixos seguros.
- **Escopo**: notificação in-app por mensagem recebida em DM, deduplicada por conversa.
- **Fora de escopo**: push/e-mail, notificação para o autor, realtime dedicado da notificação (o hub já entrega a mensagem).
