# Analyze 209 — IdP→tenant wiring (gate pré-implementação, read-only)

Cobertura FR→T:
- FR-001 → T001 (campo + validação + resolvedor editado com trim/filter) ✓
- FR-002 → T002 (flatten + helper puro + exchange) ✓ — claims extras lidas **depois** da verificação JWKS/iss/aud/exp/nonce existente; nenhuma checagem removida.
- FR-003 → T003 (`resolve_idp_tenant_org`: mapeada+membro obrigatórios, `None` sem vazar, erro propaga) + T006 (casos membro/não-membro) ✓
- FR-004 → T004 (sessão org-scoped, resposta condicional) + T006 (asserts de claims/sessão/resposta nos 3 casos) ✓
- FR-005 → regressão: contratos auth/password/select existentes verdes na leg (T009) ✓
- FR-006 → T007 (persistência no callback; ausência ⇒ `null`) ✓

Consistência/segurança: `idp_org_id` permanece seletor (ADR-0005/AGENTS) — membership no DB é a prova, obtida com a mesma query do `ensure_session_member`; a resolução roda **depois** da resolução/ativação do usuário e **antes** de criar a sessão, sem abrir `TenantTx` nova (lookups pré-tenant em pool, mesmo molde do callback atual). Feature default-off ⇒ caminho atual byte-idêntico quando desligada. Sem migração (coluna/índice já existem); único piso tocado é `auth` 28→31 nos dois arquivos do lockstep. Seats: `IdTokenClaims`/`VerifiedOidcIdentity` literais existentes inventariados (exchange + holdout) — ambos atualizados em T002/T005. Nenhum conflito de paths com sessões preservadas.

Veredito: consistente — liberar para implement (T001→T010). Ponto `[NV]` assumido: nome/shape real da claim no IdP de produção (configurável por desenho; confirmar com o operador antes de ligar em produção).
