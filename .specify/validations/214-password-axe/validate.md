# Validate — 214 axe nas rotas de senha (spec 196) (R4)

**Veredito: aprovado** (as duas superfícies passam no gate de axe existente, com zero achados, sem tocar produto).

- [x] FR-001: spec novo roda no projeto chromium com o storageState mintado — nenhuma fixture backend nova (arranjo só no `localStorage` da sessão de teste).
- [x] FR-002/003: axe WCAG 2.2 AA verde em `/change-password` (página inteira) e na seção Senha de `/settings` (escopado via include) — execução local 3 passed com as duas anotações `wcag-axe` de resumo limpo.
- [x] FR-004: helper espelha o seed-flow (settle de animações, tags canônicas, summarize, anotação, expect vazio).
- [x] FR-005: diff é só o spec novo + artefatos; suites unitárias reexecutadas verdes (153/32).
- [ ] CI remoto GREEN no head exato do PR (job `e2e-browser` advisory executa o spec novo) + ACR independente — pendentes até o PR.
- [NV] Login público segue fora do axe (sem sessão mintada aplicável) — registrado desde o ciclo 210; dark mode das rotas de senha não auditado neste ciclo (seed-flow cobre dark em outras superfícies).
