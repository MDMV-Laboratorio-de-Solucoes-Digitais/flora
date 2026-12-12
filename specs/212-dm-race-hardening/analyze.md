# Analyze 212 — DM race hardening (gate pré-implementação, read-only)

Cobertura FR→T:
- FR-001 → T001 (guarda de entrada + re-disparo único no `finally` com token corrente; load-older já é inalcançável durante catch-up porque `isLoadingMessages` troca o branch da lista) ✓
- FR-002 → T002 (drenagem síncrona pós-tick: sem `await` entre drenar e `finally`, o event loop não intercala handlers nessa janela) ✓
- FR-003 → T002 (mesmo espelho de preview do bloco `hasPending` do load inicial) ✓
- FR-004 → T003 (captura pré-banner + restauração compensada pós-tick no catch) ✓
- FR-005 → T004 (suíte server + build verdes; helpers/API intocados por construção do diff) ✓

Consistência: o deferimento é por conversa visível e limpo ao disparar (sem retry loop: catch-up re-disparado roda com `isLoadingOlder=false`); se a conversa trocar durante o load-older, o token `olderSeq`/seleção já descarta o resultado e o deferimento não casa mais (flag comparada com a conversa corrente no `finally`). Nenhum lock_, fila ou helper novo; nenhum path colide com sessões preservadas.

Veredito: consistente — liberar para implement (T001→T005). Prova é estrutural (janelas de interleave nomeadas e fechadas) + suíte existente; corrida real em browser é `[NV]` por natureza timing-dependent, registrada na evidence.
