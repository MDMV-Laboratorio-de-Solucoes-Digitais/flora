# Analyze — 193 revogação de sessões na troca de senha (gate pré-implementação)

**PASS — sem conflitos.** Consistência spec→plan→tasks verificada contra o código em 2026-12-11:

- `revoke_all_for_user` já usa `UPDATE ... is_active=false` — a variante `except_jti` é o mesmo UPDATE com predicado extra; extractor recheca `is_active`/jti por request, então inativar é revogar de fato.
- `auth.claims.jti: String` está no `AuthExtractor` — identidade da sessão atual sem lookup novo.
- Grep confirma: um único impl de `SessionRepository`, um único caller de `replace_password_hash` — assinaturas mudam sem quebrar mocks.
- Refresh distingue sessão inativa (401) — prova HTTP do contrato sem endpoints novos.
- R1 satisfeito: `decision.md` com `Veredito: go`.
