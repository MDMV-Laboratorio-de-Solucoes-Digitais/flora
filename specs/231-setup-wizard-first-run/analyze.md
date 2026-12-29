# Analyze — 231-setup-wizard-first-run

**Data**: 2026-12-28 · **Modo**: read-only
- FR-001..FR-012 mapeadas em T001–T010; nenhuma FR órfã.
- Riscos: (1) payload de descoberta vazar segredo — mitigado por tipos fechados sem campos de segredo + teste unitário que serializa com segredos customizados e afirma ausência; (2) headers forjados virarem sugestão enganosa — `Origin`/`Host` só produzem sugestão editável e `X-Forwarded-Proto` exige `trusted_proxy_hops > 0`; (3) falso `needs_attention` em dev/atrás de proxy — host local isento e `cors_origin` só avalia com `Origin`; (4) regressão do redirect de login — spec de login atualizado e testado; (5) floor DB — atualizar `rust.yml` e `FLOORS` juntos.
- Sem migration, sem dependência nova, sem alteração de probe/RLS/CORS; `POST /bootstrap` intocado.
- **Veredito**: READY — sem bloqueadores.
