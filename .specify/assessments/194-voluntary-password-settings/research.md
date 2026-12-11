# Research — 194 troca voluntária de senha em settings

Fontes primárias (código em dev@b5447a612, 2026-12-11):

- Settings (`(app)/settings/+page.svelte`, 22 linhas) é composição de seções (`ThemeSelector`, `OrganizationManager`, …) no padrão `<section class="rounded-lg border p-6 shadow-sm" aria-labelledby>` — seção nova segue o mesmo molde.
- O form da spec 192 vive inteiro dentro da página `(auth)/change-password` (estado, validações, submit fetch direto) — extraível para componente sem mudar comportamento; os testes da página usam placeholders/textos, contrato preservado na extração.
- O frontend não sabe o método de login da sessão: OIDC não tem senha local e o backend responde 401 dummy para o change-password — mostrar a seção a OIDC geraria erro enganoso. `AuthState` precisa lembrar o método (`password`/`oidc`) na persistência; login por senha e bootstrap marcam `password`, callback OIDC marca `oidc`.
- Sessões persistidas pré-194 não têm o campo ⇒ `null` ⇒ seção oculta até próximo login (default seguro).
- Spec 193: a troca voluntária também encerra as demais sessões — a descrição da seção avisa o usuário.
