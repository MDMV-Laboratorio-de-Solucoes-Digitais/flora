# Define — 196 axe nas rotas de senha

- **Problema:** as duas superfícies de senha (forçada e voluntária) nunca passaram pelo gate de axe que as demais rotas passam — um falso-negativo demonstrável do gate, não ausência de gate.
- **Sucesso verificável:** spec e2e novo visita `/change-password` (com flag ligado) e `/settings` (seção Senha visível), roda axe WCAG 2.2 AA nas duas com zero violações, seguindo o helper/anotação do seed-flow; execução local verde registrada.
- **Não-objetivos:** auditar o login (superfície pública sem sessão mintada — fica `[NV]`), mudar tokens/componentes salvo achado real do axe (se houver violação, correção mínima no escopo com evidência), promover `e2e-browser` a required (decisão de proteção = Tier 4).
