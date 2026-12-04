# Concept - 149: Limpar rascunho ao trocar de conversa em DMs

- **Slug**: `149-dm-draft-reset` · **Criado**: 2026-12-03

## Opções

1. **Limpar o rascunho em toda troca de conversa (recomendada)**
   - Introduzir um helper local (ex.: `resetDraftFor(nextId: string)`) que zera `draft` apenas quando `nextId !== selectedConversationId`, e chamá-lo nos três caminhos: `selectConversation` (após o guard de id igual), `openConversation` (após `openDm`, comparando `opened.id`) e `refresh` (ao trocar a auto-seleção).
   - Custo: poucas linhas em um único arquivo Svelte, sem estado novo, sem API, sem migration. Preserva o rascunho na mesma conversa e em falha de envio, pois o `sendMessage` continua limpo apenas no sucesso.
   - Efeito colateral aceito: o texto de A é descartado ao sair de A (não há rascunhos por conversa nesta fatia).

2. **Mapa de rascunhos por conversa**
   - `drafts: Record<string, string>` em vez de `draft` único; o textarea lê/escreve a entrada da conversa selecionada.
   - Custo: estado derivado e sincronização em cada troca, higiene ao remover conversas, decisão de UX sobre rascunhos órfãos e testes adicionais; entrega preservação além do necessário e amplia muito o apetite.

3. **Não fazer**
   - Mantém o risco de envio ao par errado e o vazamento de conteúdo; custo zero imediato, mas deixa um defeito de confiança em módulo P0 sem cobertura.

## Recomendação

Opção 1. É a menor mudança que elimina o misdirecionamento nos três gatilhos reais de troca, sem introduzir estado novo nem alterar o fluxo de envio. Reusa exclusivamente Svelte 5 e o padrão já existente da página, e pode ser verificada pelo smoke e2e com o seed atual (Alice, Bob e Carol).

## Escopo e apetite

- **Apetite**: small — uma função de UI, três chamadas e um passo e2e; sem backend, migration, dependência ou i18n.
- **In**: reset em `selectConversation`, `openConversation` e auto-seleção de `refresh`; preservação na mesma conversa e em falha de envio; reprodução e2e "digitar em A → trocar para B → vazio"; evidência/validação/release.
- **Trade-offs**: descartar o rascunho ao trocar é intencional e mais seguro que preservá-lo sem vínculo; não há aviso de descarte nem undo nesta fatia.
- **Fora de escopo**: rascunhos por conversa, persistência local/remota, aviso de descarte, backend/API/migration, redesign do composer e realtime.
