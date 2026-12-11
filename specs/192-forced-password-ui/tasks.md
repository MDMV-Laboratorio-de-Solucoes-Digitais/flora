# Tasks — 192 UI de troca forçada de senha

- [x] T001 `AuthState`: campo persistido + `login(..., flag)` + `clearMustChangePassword()`
- [x] T002 Login roteia flag → `/change-password`; guard no `(app)` layout
- [x] T003 Página `(auth)/change-password` (guards, validações cliente, submit, erros pt-BR)
- [x] T004 Chaves i18n pt-BR (`auth.changePassword.*`, `error.changePassword*`)
- [x] T005 Testes client: login sinalizado + página (guards/mismatch/fraca/igual/401/sucesso/persistência)
- [x] T006 Gates frontend: `bun run check`, lint, unit server+client, build; captura real headless
- [ ] T007 PR com tríade (CI head exato + roteiro + ACR) e merge em `dev`
