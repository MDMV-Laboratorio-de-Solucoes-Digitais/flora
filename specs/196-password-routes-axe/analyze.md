# Analyze — 196 axe nas rotas de senha (gate pré-implementação)

**PASS — sem conflitos.** Consistência spec→plan→tasks verificada contra o código em 2026-12-11:

- `testMatch: '**/*.e2e.ts'` + projeto chromium com `storageState` do setup — arquivo novo é descoberto sem tocar config; `workers:1`/`retries:0` preservam o one-shot do seed-flow (os casos novos não rotacionam sessão via select-org, mas compartilham o mesmo mundo).
- O arranjo via `page.evaluate` sobre o `flora.auth.v1` mintado é o mesmo mecanismo que o `AuthState` lê no boot — estado real da UI, sem mock de rede ou de componente.
- O include do axe na section impede que achados pré-existentes de outras seções de settings (RoleManager etc., já auditados em dark mode no seed-flow) dominem o caso novo.
- R1 satisfeito: `decision.md` com `Veredito: go`.
