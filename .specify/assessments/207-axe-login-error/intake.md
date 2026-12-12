# Intake — 207 axe nas variantes ?error= do login (GOV)

- **Origem:** lacuna nomeada nos ciclos 220/223: a superfície `/login?error=session_expired` (spec 213, expiração de sessão na troca de senha) e o fallback genérico de erro renderizam mensagens distintas nunca auditadas pelo axe — a alegação "zero violações" do caso público não as cobre.
- **Estado:** `workspace-password-routes-a11y.e2e.ts` audita login público, página forçada e seção de settings (specs 196/202), sempre sem o parâmetro `error`.
