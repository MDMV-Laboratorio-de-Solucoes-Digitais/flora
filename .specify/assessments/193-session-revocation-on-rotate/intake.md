# Intake — 193 revogação de sessões na troca de senha (limitação v1 da spec 191)

- **Origem:** limitação documentada na spec 191 e na ACR do PR #795 (advisory): após `POST /auth/change-password`, sessões emitidas antes da troca seguiam válidas até refresh/expiração. O ciclo 210 fechou a UI; este ciclo fecha o backend.
- **Estado:** `change_password` (auth.rs) verifica a atual, grava o novo hash (`replace_password_hash` sem predicado — corrida verify→replace viável entre sessões concorrentes do mesmo usuário) e limpa o flag; nenhuma sessão é tocada.
