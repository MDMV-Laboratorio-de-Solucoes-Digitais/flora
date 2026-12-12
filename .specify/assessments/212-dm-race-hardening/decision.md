# Decision — 212 DM race hardening

Veredito: go

- **Problema [EV]**: corridas catch-up×load-older na página de DMs podem perder updates/deletes bufferizados, atropelar a lista com merge do catch-up e deixar o preview stale (análise em `research.md`, advisories da ACR do #840).
- **Classificação**: `CORREÇÃO` — races com reprodução conceitual determinística por inspeção do código (janelas de interleave nomeadas), comportamento preservado declarado antes do fix: fluxos normais (load inicial, load-older sem eventos concorrentes, catch-up sem load-older, envio de mensagem) byte-idênticos.
- **Score 80/20**: impacto 2 × confiança 4 × fechamento 1 × esforço⁻¹ 4 × risco⁻¹ 4 = **128/3125** (maior eleito; prep SECURITY DEFINER 96, auditoria 72, cursor tupla 72; GOV sem candidato que passe o filtro do Anexo F — agregador/cargo-vet são decisão SE/Tier-4).
- **Consumidor nomeado:** usuário de DM que reconecta o WS (ou recebe catch-up) enquanto carrega mensagens antigas — update/delete não some nem ressuscita, preview fica consistente.
- **DoD:** as três corridas fechadas por construção (exclusão mútua com deferimento, drenagem pós-tick sem janela, ressync de preview) + compensação de scroll no erro; gates front-end verdes (check/lint/unit/build); tríade de merge (CI verde no head exato, evidência, ACR).
- **Rollback**: reverter o merge (nenhum estado persistido novo).
- **Fora de escopo**: filas de serialização genéricas de requests; mudanças nos helpers de merge/catch-up; typing/reaction (sem requisito).
