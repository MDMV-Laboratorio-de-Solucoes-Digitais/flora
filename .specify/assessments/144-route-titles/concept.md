# Concept - 144: Título por rota e mailto com destinatário

- **`app.html`**: remover `<title>Flora</title>`; o título passa a existir só em `svelte:head` de cada rota.
- **Títulos** (sufixo `· Flora`): Canais, Tarefas, Arquivos, Notificações, Configurações, Mensagens diretas, Selecionar organização, Entrar, Autenticando, Demonstração, Playwright.
- **`mailto:`** com `contato@mdmv.com.br` em FinalCta/OpenSource/SiteFooter (assunto e corpo preservados).
- **Testes duráveis**: assertions `toHaveTitle` no smoke `seed-flow` após cada navegação já existente; bloco final deslogado `/login` -> "Voltar ao início" -> landing (regressão do A4). Sonda de navegador cobre navegação client-side entre rotas do app.
