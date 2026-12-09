# Analyze — 185 (read-only)

- Semântica de acesso cross-org espelha list_messages/post_message (lookup + ChannelNotAccessible) — nenhuma superfície nova de vazamento.
- Cascade FK de messages→channels já existe (ON DELETE CASCADE): delete físico é o comportamento do schema; sem soft-delete nesta fatia (registrado como limitação).
- Rename não pode colidir com nada (sem unique em channels) — sem tratamento especial.
- Risco E2E: seed-flow não renomeia/apaga canais hoje; Member mantém create/post (inalterados).
