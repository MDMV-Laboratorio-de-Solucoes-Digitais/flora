# Problem - 144: Título por rota e mailto com destinatário

1. **Título errado em SPA**: o fallback estático precede os títulos gerenciados no `<head>`; em navegação client-side (ex.: `/login` -> `/` pelo link "Voltar ao início"), `document.title` permanece "Flora" mesmo quando a rota tem título próprio.
2. **Rotas sem título**: `(app)/channels|tasks|files|notifications|settings|dms|select-org`, `(auth)/login|callback`, `demo`, `demo/playwright` não definem `<title>`; a aba mostra "Flora" para todo o app.
3. **CTAs sem destinatário**: `FinalCta.svelte`, `OpenSource.svelte`, `SiteFooter.svelte` abrem `mailto:` vazio.
