# Bug — Enter no campo de senha não envia o login (2026-12-16)

## Sintoma (reportado pelo SWE)

Na tela de login, digitar a senha e apertar `<Enter>` não envia o
formulário; só o clique no botão "Entrar" funciona.

## Causa (leitura de código `[EV]`)

Em `apps/frontend/src/routes/(auth)/login/+page.svelte`, o ramo de
login (`{:else}`, ~linhas 298–331) renderiza os inputs de e-mail/senha
fora de qualquer `<form>`, com o botão "Entrar" disparando
`onclick={handleLogin}`. Sem form não existe submissão implícita por
Enter. O ramo de bootstrap da mesma tela e o `PasswordChangeForm` já
usam `<form onsubmit>` + botão `type="submit"` corretamente.

## Comportamento preservado

- Clique em "Entrar" continua chamando o mesmo `handleLogin`
  (mesma guarda `isSubmitting`, mesmas mensagens de erro).
- Botão SSO permanece ação separada (vira `type="button"` explícito).
- Layout idêntico: o `<form>` recebe `class="contents"`, então o flex
  gap do Card entre header/content/footer não muda.
- Nenhuma mudança de API, validação ou mensagens.
