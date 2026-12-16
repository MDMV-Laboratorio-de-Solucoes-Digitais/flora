# Fix — form real no ramo de login (2026-12-16)

## Mudanças

- `apps/frontend/src/routes/(auth)/login/+page.svelte`: o ramo de login
  (header/content/footer) passa a ficar dentro de
  `<form novalidate class="contents" onsubmit={(event) => { event.preventDefault(); void handleLogin(); }}>`;
  o botão "Entrar" vira `type="submit"` (default button da submissão
  implícita) e o "Entrar com SSO" vira `type="button"`.
- `apps/frontend/src/routes/(auth)/login-error.svelte.spec.ts`: teste de
  regressão "envia o login ao apertar Enter no campo de senha"
  (browser/headless Chromium, mesma infra dos demais specs da página):
  preenche e-mail/senha, foca a senha, `userEvent.keyboard('{Enter}')`,
  espera `authState.token` e confere a chamada ao endpoint
  `/api/v1/auth/password/login`.

## Fora de escopo

- Bootstrap branch (já tinha form), `PasswordChangeForm` (idem),
  validação client-side nova, i18n.
