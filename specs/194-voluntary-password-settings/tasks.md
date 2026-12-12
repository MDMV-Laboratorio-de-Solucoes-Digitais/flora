# Tasks — 194 troca voluntária de senha em settings

- [x] T001 Extrair `PasswordChangeForm` e religar a página forçada (sem mudar textos/placeholders)
- [x] T002 `authMethod` no AuthState + callers (senha/bootstrap/callback)
- [x] T003 Seção `PasswordChangeSettings` em settings (condicional por método, confirmação `role="status"`)
- [x] T004 Chaves i18n `settings.password.*`/`settings.passwordChanged`
- [x] T005 Testes client: seção por método, mismatch sem rede, sucesso+confirmação, persistência
- [x] T006 Gates frontend (check/lint/server/client/build) + captura real headless
- [ ] T007 PR com tríade (CI head exato + roteiro + ACR) e merge em `dev`
