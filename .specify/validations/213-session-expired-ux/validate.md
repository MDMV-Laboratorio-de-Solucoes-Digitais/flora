# Validate — 213 401 de sessão expirada no form de senha (spec 195) (R4)

**Veredito: aprovado** (bug reproduzido por construção nos testes novos e corrigido no ponto único).

- [x] FR-001 preservado: teste pré-existente do 401 `invalid_credentials` segue verde sem alteração ("Senha atual incorreta.", sessão viva, sem navegação).
- [x] FR-002: 401 texto puro do extractor nas duas superfícies ⇒ token local nulo + goto `/login?error=session_expired` (testes novos nas suítes forçada e settings).
- [x] FR-003: login exibe "Sua sessão expirou. Entre novamente." com o parâmetro (teste novo); demais códigos intactos.
- [x] FR-004: nenhum arquivo backend no diff; 422/policy/mismatch inalterados (suíte verde).
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendentes até o PR.
- [NV] Formato futuro do corpo do extractor (o ramo trata qualquer 401 ≠ `invalid_credentials` como sessão — robusto por construção, registrado no design); Safari/iOS.
