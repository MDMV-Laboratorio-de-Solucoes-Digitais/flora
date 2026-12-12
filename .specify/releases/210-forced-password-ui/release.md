# Release — 210 UI de troca forçada de senha (spec 192)

- Slug: `210-forced-password-ui`
- SemVer (documental): MINOR — frontend consome a capacidade entregue pela spec 191; no bump in this PR.
- Changelog:
  - `feat(frontend)`: página `/change-password` (rota `(auth)`) para usuários provisionados por admin com senha inicial conhecida — login por senha sinalizado (`must_change_password`) pousa nela, o guard do layout `(app)` desvia qualquer navegação enquanto o flag está ligado, e a troca (atual/nova/confirmação, validações cliente de policy/mismatch/igual-à-atual, erros pt-BR) conclui via `POST /auth/change-password` limpando o flag persistido no `AuthState`.
  - `test(frontend)`: 9 casos novos no projeto Vitest `client` (job required) — login sinalizado, guards da página, validações sem rede, 401 sem derrubar sessão, sucesso com flag limpo persistido, persistência do estado.
  - Captura real headless do fluxo completo (bootstrap → provisiona → login → troca → `/select-org`) com script versionado em `.specify/validations/210-forced-password-ui/capture.mjs`.
- Rollback: revert the merge commit (frontend-only, aditivo; backend da spec 191 intacto).
- Communication: PR body; STATE/PROGRESSO notes.
