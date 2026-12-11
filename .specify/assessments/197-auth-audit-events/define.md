# Define — 197 eventos de auditoria de autenticação

- **Problema:** eventos de segurança de autenticação (login, falha com motivo, troca com revogações) não deixam rastro estruturado — diagnóstico de incidente vira mineração de banco.
- **Sucesso verificável:** handler emite `tracing::info!` `audit password_login_succeeded` (user_id, must_change_password), `audit password_login_failed` (reason interno: unknown_user/inactive_user/no_password_hash/wrong_password/wildcard_consumed) e `audit password_change_completed` (user_id, revoked_sessions, was_forced); a resposta da troca ganha `revoked_sessions` (contrato assevera 1 no cenário da spec 193).
- **Não-objetivos:** tabela de auditoria persistida/OTLP (follow-up de observabilidade), logar e-mail/IP/UA, mudar qualquer resposta de erro (401 segue uniforme), exibir a contagem na UI (follow-up frontend registrado).
