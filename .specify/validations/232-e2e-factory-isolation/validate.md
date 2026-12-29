# Validate — 232-e2e-factory-isolation (R4)

- **Data:** 2026-12-28 · **Status:** APROVADO (condicionado à execução do teste local/CI)
- **Roteiro/evidência:** `.specify/validations/232-e2e-factory-isolation/{test-roadmap,evidence}.md`
- **Bug:** `.specify/bugs/e2e-factory-isolation/{assessment,fix,test}.md`

| Critério | Evidência | Resultado |
|---|---|---|
| Cenário positivo `factory:read` mantido | teste E2E local + CI `e2e-browser` | PASS local (CI `[NV]`) |
| Cenário negativo `org:admin` mantido | teste E2E local + CI `e2e-browser` | PASS local (CI `[NV]`) |
| Zero requests ao bucket da API nos novos cenários | handler `**/api/**` cobre todas as chamadas; requests restantes respondidas por fixture | PASS |
| Título não supera o que o teste prova | nomes "(fixtures no browser)" e proxy real no Vitest | PASS |
| Sem mudança de produto/CI/rate limit | diff somente em teste + docs/mídia | PASS |

**R4 APROVADO** para PR em `dev`; lacuna `[NV]` CI remoto.
