# Converge — 141: Gestão de mensagens do próprio autor e autoria escopada à organização (append-only)

## 2026-12-01 — convergência inicial

- `T001` (`#492`): `PgUserRepository::find_member_users_in_tx` (JOIN `memberships`, escopo `organization_id`) e `enrich_messages`/`enrich_single_message` recebendo o executor da `TenantTx` + `org_id`, chamados **dentro** do bloco transacional dos cinco caminhos (`list` recente, `?after=`, `POST`, `PATCH`, `DELETE`); `sender_name`/`sender_avatar_url` ficam nulos para `sender_id` sem membership, preservando `sender_id`. Contrato `db_messages_hide_cross_org_sender_name` (6/6 com PG18), piso `messaging 5 -> 6` (`96` total) em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.
- `T002` (`#493`): `isEdited` no modelo/mapper; helpers `canManageMessage`/`messageActionEndpoint`; `ChatLayout.svelte` com Editar/Excluir apenas para o próprio autor, edição inline (`PATCH`), exclusão com confirmação (`DELETE`), selo `editada` (mensagem e resposta), foco devolvido ao botão/lista, `role="alert"` para erro e `role="status" aria-live="polite"` para edição/exclusão; chaves i18n novas.
- `T003` (`#494`): Vitest `server` dos helpers (25 arquivos / 110 testes), E2E do repositório estendido (editar → selo → excluir; outro autor sem controles), sonda focada em navegador real (8/8 PASS) com capturas `03b-chat-edited.png`/`03c-chat-deleted.png`, artefatos R4/R7.
- Divergências de escopo: nenhuma. O ambiente local sofreu contenção de host (outras sessões) e um reboot; o Postgres descartável foi reiniciado e os gates reexecutados. A suíte E2E completa é instável sob essa carga por timeout interno de 180 s; a sonda focada cobre o roteiro do ciclo — registrado em `evidence.md` sem alterar o teste.
- Correções de ACR (rodada 1): região viva de sucesso (`role="status"`) para edição/exclusão; selo `editada` também em respostas de thread; fixtures de `MessageStore` com `isEdited`; asserção E2E de que mensagem de outro autor não expõe controles.

- **Correção - 2026-12-02**: a execução final do `test:unit` no ciclo 141 fechou em **25 arquivos / 111 testes**; o registro acima preserva a contagem anterior.
