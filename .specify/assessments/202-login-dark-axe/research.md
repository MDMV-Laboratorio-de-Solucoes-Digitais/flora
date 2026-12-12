# Research — 202 axe do login público e do dark mode das rotas de senha

Fontes primárias (código em dev@73ea0be95, 2026-12-12):

- O spec 196 roda no contexto com `storageState` mintado; a página de login não redireciona autenticados (só lê `?error=`), mas auditá-la com sessão mintada não reproduz a entrada pública real.
- O seed-flow já prova o padrão de contexto limpo via fixture `browser` e o helper `enableDarkMode` (`emulateMedia` dark + `localStorage flora.theme` + classe `dark` no `<html>` + settle) usado nas auditorias dark existentes (`/dms (dark mode)` etc.).
- As rotas de senha reusam os mesmos tokens/Card do design system auditados em light — o risco residual específico do dark é contraste sobre superfícies escuras (tokens `dark:`), exatamente o que o axe mede.
- Nenhum endpoint novo é exercitado: login público só lê bootstrap status; dark cases reusam os arranjos de storage dos casos light.
