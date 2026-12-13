# Shape — 220 pool-direct sessions

## Option 1 — Não fazer nada (manter resíduo documentado)
Appetite: `small` (zero). O achado continua renascendo em cada ACR e o flip RLS herda a armadilha. Rejeitada: o censo já provou que não há custo de remoção além do teste único.

## Option 2 — Remover a superfície morta (recommended)
Apagar do trait, da impl e do service os 6 métodos sem consumidor vivo pool-direct (`find_by_id`, `find_active_by_user_id`, `update_last_activity`, `revoke_all_for_user`, variante pool de `revoke_for_user_and_organization`, `clean_expired`) e os 2 wrappers mortos do service; reescrever a única asserção consumidora (contrato de rotação) com query direta sobre `sessions`. Nenhuma migration; probe e pisos intactos. Appetite: `small`.
- Trade-offs: perde-se a "utilidade pronta" de janitor/touch — que nunca funcionou sob o modelo de segurança atual e teria de nascer endurecida de qualquer forma.
- Rabbit holes: algum chamador dinâmico fora do grep (macros, re-export) — mitigado por `cargo test/clippy --workspace` (o compilador é o censo final).
- O que derruba: se a suíte/leg DB acusar consumidor oculto — aí o método volta endurecido na Option 3.

**Recommended option:** Option 2 — remoção da superfície pool-direct morta de sessões, com a asserção do contrato de rotação reescrita por query direta.

## Option 3 — Endurecer tudo via secdef/TenantTx
Novas funções SECURITY DEFINER (find_by_id, list-active, touch, revoke-all, purge) + bootstrap + probe 11→16 + grants. Appetite: `medium`. Preserva API morta pagando machinery permanente; sem consumidor, viola o filtro de consumidor. Rejeitada agora; volta como desenho se janitor/activity-touch ganharem consumidor real.

## Fora do shape (Out of scope da recomendada)
Janitor de expiradas; touch de atividade no extractor; endurecer outros repositórios; mudar probe/migrations/pisos; promover a `main` (PR #903 segue com o SWE).

## Assumptions to Validate
- A1: a asserção reescrita mantém a força probatória (exatamente 1 ativa pós-rotação) — leg DB de auth local prova.
- A2: nenhum chamador oculto — `cargo clippy/test --workspace --all-targets` é a prova compilada.
