# Shape — 203 aviso de sessões encerradas na troca de senha

1. **`PasswordChangeForm`:** prop `onsuccess: (revokedSessions: number) => void`; no sucesso, lê o JSON (parse protegido) extraindo `revoked_sessions` numérico >0 (default 0) e repassa; pagina forçada ignora o argumento (handler sem parâmetro, navegação intacta).
2. **`PasswordChangeSettings`:** estado vira `successMessage: string | null`; sucesso com contagem >0 usa `format('settings.passwordChangedWithRevoked', {revoked})`, senão a chave atual.
3. **i18n:** chave nova `settings.passwordChangedWithRevoked`.
4. **Testes:** caso novo no spec de settings (stub com `revoked_sessions: 2` ⇒ mensagem com contagem; caso existente sem o campo segue mensagem simples); e2e novo `workspace-revoked-notice.e2e.ts` (org própria via API, 2 sessões, troca voluntária ⇒ aviso com 1; screenshot sob `E2E_SCREENSHOT_DIR`).
