# Validação R4 — ciclo 142: Landing pública da Flora e separação do login (`/login`)

- **Status**: PASS local; `[NV]` CI remoto no head do PR, ACR pós-push e promoção `dev -> main`.
- **Comportamento final**: `/` serve a landing pública (marketing) sem autenticação; `/login` concentra bootstrap/senha/OIDC com retorno para `/`; guards, invalidação, logout e erros de callback apontam para `/login`; navegação e foco acessíveis em desktop e mobile.
- **Evidência**: `.specify/validations/142-landing-page/evidence.md` (tabela comando → saída), `captures/{landing-desktop,login,landing-mobile-menu}.png` e `test-roadmap.md`.
- **Gates**: frontend `check` 0/0, `lint` limpo, Vitest `server` 25 arquivos / 111 testes, `build` ok; sonda em navegador real 12/12; axe WCAG 2.2 AA sem achados em `/`, `/login` e mobile.

## Agentic Code Review

- Rodada 1 (`ACR142Landing`, contexto/provider independente): ver comentário do PR.

## Rollback

Reverter o merge do PR; sem migration, dados ou dependências novas.
