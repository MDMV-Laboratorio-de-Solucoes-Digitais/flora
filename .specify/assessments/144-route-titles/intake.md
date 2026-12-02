# Intake - 144: Título por rota e mailto com destinatário

- **Slug**: `144-route-titles` · **Data**: 2026-12-02
- **Origem**: advisories A1/A4/A5 do ACR de promoção (#510) e código atual: `app.html` tem fallback `<title>Flora</title>` após `%sveltekit.head%`; só a landing define título, então as demais rotas caem no fallback e, em navegação client-side, o título gerenciado fica depois do fallback → `document.title` continua "Flora".
- **Bônus**: três CTAs da landing usam `mailto:?subject=...` sem destinatário (abrem composição vazia); o endereço canônico `contato@mdmv.com.br` já existe em `SiteFooter.svelte`.
