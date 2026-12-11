# Plan — 200 screenshots antes/depois obrigatórios em PRs de UI

## Arquivos

- `.specify/validations/210-forced-password-ui/captures/before-login.png` (novo) + `after-change-password.png`, `after-select-org.png` (cópias de `/tmp/opencode/210-shots/`).
- `.specify/validations/212-settings-password/captures/before-settings.png` (novo) + `after-settings.png`, `after-settings-success.png` (cópias de `/tmp/opencode/212-shots/`).
- `.specify/validations/213-session-expired-ux/captures/before-login.png` (cópia) + `after-session-expired.png` (novo).
- `.specify/validations/217-tasks-import-ui/captures/before-tasks-header.png` (novo, build `9f2b96e81`) + `after-import-json.png` (cópia de `/tmp/opencode/217-shots/`).
- `AGENTS.md` — bullet da convenção na seção Frontend.
- Artefatos 200/218 (assess/spec/validations/release/STATE/PROGRESSO).

## Roteiro de captura

Stack local: DB `flora` fresco, API atual (binário compartilhado), preview atual :4173 e preview pré-217 :4174 (worktree separada em `9f2b96e81`); setup do Playwright minta a sessão alice; script único gera login/antes-depois/settings e header antigo com asserts de presença/ausência das superfícies.
