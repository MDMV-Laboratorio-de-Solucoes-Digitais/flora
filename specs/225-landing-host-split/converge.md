# Converge 225 — landing host-split (append-only)

- Desenho fiel à Option 2 do assess: mesmo build, decisão por host só na raiz (`/`), CTAs absolutos só no host público.
- Ajustes de implementação registrados: (1) tipo `Handle` importado de `@sveltejs/kit/hooks` (Kit 3.1.1 não o exporta da raiz — provado pelo svelte-check); (2) no `SiteFooter` o `loginHref` é `const` simples, não `$derived` (warning `state_referenced_locally`: o hostname é fixo na vida do componente e as colunas são estáticas) — o `SiteNav` mantém `$derived` por uso reativo no template.
- Prova local do redirect exigiu o entry `node build` (adapter-node) em vez de `vite preview` (guarda `preview.allowedHosts` barra Host falsificado — é do Vite, não da app) e Chromium com `--host-resolver-rules` para as capturas (override de `Host:` via header é rejeitado pelo Chromium).
- Pendente: CI remoto no head exato + ACR (tríade).
