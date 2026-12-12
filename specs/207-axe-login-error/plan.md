# Plan — 207 axe nas variantes ?error= do login

## Arquivos

- `apps/frontend/tests/e2e/workspace-password-routes-a11y.e2e.ts` (único arquivo de código):
  - caso novo sessionless logo após o login público: loop `session_expired`/`sso_failed`, mensagem visível + `auditAccessibility` por variante;
  - título do describe ganha a spec 207.

## Notas

- Sem PNGs (mudança só de teste, sem superfície de produto — precedente specs 196/202).
- Sem impacto de ordenação: contexto sem sessão não rotaciona jti.
