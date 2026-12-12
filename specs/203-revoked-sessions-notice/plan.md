# Plan — 203 aviso de sessões encerradas na troca de senha

## Arquivos

- `apps/frontend/src/lib/components/auth/PasswordChangeForm.svelte` — parse defensivo do sucesso + `onsuccess(revokedSessions)`.
- `apps/frontend/src/lib/components/settings/PasswordChangeSettings.svelte` — `successMessage` com/sem contagem.
- `apps/frontend/src/lib/i18n/pt-BR.ts` — `settings.passwordChangedWithRevoked`.
- `apps/frontend/src/lib/components/settings/PasswordChangeSettings.svelte.spec.ts` — caso com `revoked_sessions: 2`.
- `apps/frontend/tests/e2e/workspace-revoked-notice.e2e.ts` — NOVO (último na ordem alfabética; org própria via API, sem tocar o mundo seed): bootstrap → provisiona membro sinalizado → login UI (forçada) → login API (2ª sessão) → settings troca voluntária ⇒ aviso com 1; screenshot sob `E2E_SCREENSHOT_DIR`.
- Capturas: antes = par já versionado do 212 (`captures/after-settings-success.png`, mensagem simples); depois = screenshot do e2e novo em `validations/221-*/captures/`.
