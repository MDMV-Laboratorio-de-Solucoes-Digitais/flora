# Tasks — 142: Landing pública da Flora e separação do login (`/login`)

- [x] **T001** `[142-landing-page]` ~~criar~~ herdado e consolidado: 12 componentes em `$lib/components/landing/*` + rota `(marketing)/+page.svelte` com `<title>`/`description`, skip link e âncoras; tokens de tipografia/cor em `layout.css`.
- [x] **T002** `[142-landing-page]` herdado: mover o login para `(auth)/login/+page.svelte` e atualizar guards/redirects (`(app)/+layout.svelte`, `+layout.svelte`, `(auth)/callback`) e “Voltar ao início”.
- [x] **T003** `[142-landing-page]` desta sessão: merge com `dev@b6aace9854`, gates frontend (`check`/`lint`/`unit`/`build`), sonda de navegador em `/` e `/login` com capturas, artefatos SDD/R4/R7 e PR.
