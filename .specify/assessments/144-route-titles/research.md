# Research - 144: Título por rota e mailto com destinatário

- **Pesquisa externa**: não executada; decisão local, sem dependência de serviço.
- **Opções comparadas** para o título:
 1. Manter fallback e corrigir ordem no cliente (script) — frágil, depende de detalhes internos do gerenciador de head do SvelteKit.
 2. Fallback apenas no `+layout.svelte` — o head do layout precede o da página, reproduzindo o bug.
 3. **Remover o fallback estático e dar título a cada rota** — SSR e navegação client-side usam um único título gerenciado; é o caminho documentado do SvelteKit. **Escolhida**.
- **Mailto**: reutilizar `contato@mdmv.com.br`, o único endereço canônico no repositório (SiteFooter), em vez de inventar novo.
