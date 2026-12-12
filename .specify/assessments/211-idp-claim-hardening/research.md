# Research — 211 IdP claim hardening

Verificado em `github/dev@3643cb9f92`:

- ACr do #841 (comentário 7656074232) registrou os 4 advisories como não-bloqueantes; nenhum foi corrigido nos ciclos 228 (escopo disjunto).
- (1)+(2): os contratos `db_oidc_callback_mapped_*` asseveram a row da sessão; `db_oidc_callback_configured_claim_absent_*` só assevera resposta+claims. O branch não-mapeado (`tenant.rs` `find_by_idp_org_id` → `None`) tem o mesmo fallback observável do caso não-membro, mas sem contrato próprio.
- (3): `extract_idp_org_id` lê apenas `extra` (flatten); um nome configurado igual a campo tipado (`sub`, `iss`, `aud`, `exp`, `nonce`, `email`, `email_verified`, `name`) nunca casa em `extra` → resolução silenciosamente desligada. `OidcConfig::validate` não rejeita esses nomes hoje.
- (4): `login()` em `AuthState.svelte.ts` não toca `workspaceId`; `setOrganization` já o limpa (precedente interno + teste existente 'should set organization… clear workspace'). Callers de produção de `login()`: callback OIDC e login por senha (autenticação fresca); `setSession` (que delega a `login`) não tem callers de produção. Impacto atual é UX-only porque o servidor rejeita seletor cross-org com 422.
