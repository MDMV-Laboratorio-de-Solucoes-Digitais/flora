# Intake — 191 must_change_password (DEFER do INBOX lights-out)

- **Origem:** `INBOX-flora-lights-out-fechamento-2026-12-01.md` (Autonoma), item DEFER-1 da qualificação 137: `must_change_password` no primeiro login para usuários provisionados por administradores (OWASP ASVS v6.4), exigia migration dedicada.
- **Estado:** desde o ciclo 135, `POST /roles/members` pode provisionar usuário local com senha gerada CSPRNG conhecida pelo admin provisionador — esse usuário nunca é forçado a rotacionar. O flag não existe em nenhum lugar (`grep must_change_password` = 0).
- **Consumidor:** usuários provisionados + admins (defesa em profundidade de credencial inicial).
