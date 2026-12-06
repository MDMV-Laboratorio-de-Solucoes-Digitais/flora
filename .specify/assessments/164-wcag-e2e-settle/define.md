# Define - 164

- **Escopo**: (1) `auditAccessibility` estabiliza animações antes de analisar; (2) URL hardcoded `:3000` do login de checagem (`seed-flow.e2e.ts:943`) passa a usar `E2E_API_ORIGIN` (mesmo padrão de `seed.setup.ts:9`), destravando a prova local em porta alternativa.
- **Fora de escopo**: redesenho do botão/tokens (contraste real conforme), `prefers-reduced-motion` no harness, estabilizar outros audits ad-hoc além do helper.
