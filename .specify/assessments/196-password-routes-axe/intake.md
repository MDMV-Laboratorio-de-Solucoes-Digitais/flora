# Intake — 196 axe nas rotas de senha (falso-negativo do gate de a11y)

- **Origem:** `[NV]` herdado nas validações dos ciclos 210/212/213 ("axe dedicado às rotas de senha").
- **Estado:** o seed-flow audita ~19 superfícies com axe WCAG 2.2 AA e falha em qualquer achado — inclusive `/settings` em dark mode — mas a sessão mintada não tem `authMethod`, então a seção "Senha" (spec 194) está sempre oculta no e2e, e `/change-password` (spec 192) nunca é visitada. As superfícies de senha têm cobertura de axe igual a zero apesar do gate existir.
