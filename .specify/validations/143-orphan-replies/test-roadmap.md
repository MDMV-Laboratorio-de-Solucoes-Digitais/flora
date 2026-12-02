# Test Roadmap — 143: Respostas de thread visíveis após exclusão do pai

- **Slug**: `143-orphan-replies` · **Data**: 2026-12-02
- **Escopo**: FR-001..FR-005 (`T001`–`T003`).
- **Pré-condições**: `bun install` em `apps/frontend`; preview do build; API + Postgres 18 descartáveis com seed (`dev-seed.sql` + sessão mintada) para a sonda com autenticação.
- **Superfícies**: UI (`/channels`) e CLI (frontend gates).
- **Rollback**: reverter o merge do PR; sem dados/migrations.

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run check` | 0 erros | sim |
| 2 | `bun run lint` (escopo nos arquivos alterados) + full em CI | limpo | sim |
| 3 | `bun run test:unit -- --run --project server` | todos verdes (inclui novo teste do helper) | sim |
| 4 | `bun run build` | ok | sim |
| 5 | Sonda: postar pai; responder via thread | resposta visível sob o pai | sim |
| 6 | Sonda: excluir o pai (autor) | pai some; resposta continua visível na seção “Respostas a mensagens excluídas” | sim |
| 7 | Sonda: axe em `/channels` | 0 violações | sim |
| 8 | Sonda: captura da seção de órfãs | PNG íntegro | sim |
