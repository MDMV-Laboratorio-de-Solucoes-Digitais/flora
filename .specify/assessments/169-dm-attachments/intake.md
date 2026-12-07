# Intake - 169

- **Gap**: anexos em DM continuam ausentes (auditoria 2026-12-02: "DMs ... anexos continuam ausentes"; `OBJETIVO.md`/`ROADMAP.md`). É o último item implementável explícito do Seed em DMs.
- **Hoje [EV]**: `dm_messages` guarda apenas `content` (`flora-core/src/migrations/sql/20261202000001_dm_conversations.sql:22-31`); o módulo de arquivos é escopado por workspace (`files.workspace_id`), e DMs são escopadas por organização/conversa, então o fluxo de `/files` não serve para anexos de DM.
- **Consumidor**: usuários de DM (envio e download pelo par), UI em `apps/frontend/src/routes/(app)/dms`.
- **Escopo**: um anexo por mensagem, upload após o envio, download autenticado, metadados na listagem, remoção best-effort ao apagar a mensagem.
- **Fora de escopo**: múltiplos anexos, preview inline, quota de org/workspace para DMs, S3/RustFS.
- **Evidência**: `flora-api/src/routes/dms.rs` (rotas atuais), `flora-core/src/services/file_service.rs` (staging/storage existentes).
