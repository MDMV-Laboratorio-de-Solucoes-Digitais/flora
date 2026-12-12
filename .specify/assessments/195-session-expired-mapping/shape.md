# Shape — 195 401 de sessão expirada no form de senha

1. **`PasswordChangeForm`:** no ramo `!response.ok`, ler o corpo antes de mapear; `401` com `body.error === 'invalid_credentials'` ⇒ mensagem atual (preserved); qualquer outro `401` ⇒ `authState.logout()` + `goto('/login?error=session_expired')`.
2. **Login:** `error=session_expired` exibe a chave nova `error.sessionExpired`; demais códigos seguem `error.ssoFailed` como hoje.
3. **i18n:** nova chave `error.sessionExpired`.
4. **Testes client:** regressão do 401-credencial (existente, intacto) + casos novos: 401 texto puro do extractor na página forçada e na seção settings (logout + goto com parâmetro), e a mensagem exibida no login via `?error=session_expired`.
