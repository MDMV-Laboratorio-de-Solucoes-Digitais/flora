# Tasks — 195 401 de sessão expirada no form de senha

- [x] T001 `PasswordChangeForm`: discriminar 401 credencial vs sessão; sessão ⇒ logout + goto login
- [x] T002 Login: mensagem própria p/ `?error=session_expired`; chave i18n `error.sessionExpired`
- [x] T003 Testes client: sessão (texto puro) nas duas superfícies + mensagem no login; regressão intacta
- [x] T004 Gates frontend: check/lint/server/client/build
- [ ] T005 PR com tríade (CI head exato + roteiro + ACR) e merge em `dev`
