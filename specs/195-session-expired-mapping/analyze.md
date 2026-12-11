# Analyze — 195 401 de sessão expirada no form de senha (gate pré-implementação)

**PASS — sem conflitos.** Consistência spec→plan→tasks verificada contra o código em 2026-12-11:

- Os dois formatos de 401 foram lidos no código: handler JSON `invalid_credentials` (error.rs) vs rejeição do extractor em texto puro `(StatusCode, String)` — discriminação determinística sem mudar o backend.
- `PasswordChangeForm` é o único ponto de submit (forçado e settings reusam) — correção em um lugar só.
- A página de login já consome `?error=` no `onMount`; parâmetro novo é aditivo e não colide com os códigos existentes (`exchange_failed`, `missing_code_or_state` etc. seguem `ssoFailed`).
- R1 satisfeito: `decision.md` com `Veredito: go`; comportamento preservado declarado no intake (fluxo de bug).
