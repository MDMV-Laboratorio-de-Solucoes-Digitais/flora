# Research - 169

## Opções

1. **Referenciar um file existente de `/files` por id.** Rejeitada: `files` é escopada por workspace e o download exige membership no workspace; o outro participante da DM normalmente não é membro, e o isolamento da DM não seria respeitado.
2. **Nova tabela `dm_attachments`.** Funciona, mas adiciona join/lista por mensagem, mais queries e DTO aninhado para um caso de um anexo por mensagem.
3. **Colunas de anexo em `dm_messages` (escolhida).** Uma mensagem tem no máximo um anexo; as queries de mensagem já são a lista; metadados acompanham o DTO sem N+1. Migração aditiva com CHECK all-or-nothing.
4. **Enviar anexo junto do `content` (multipart no create).** Rejeitada: quebraria o contrato JSON atual do `POST /messages` e o cliente. O fluxo em dois passos (enviar, depois anexar) preserva o contrato.

## Infra

- O `FileService` já encapsula `LocalFileSystem` e a validação de nome/MIME/sniff (`sanitize_display_name`, `normalize_mime`, `is_allowed_mime`, `sniff_mime`, `put_stream`).
- O limite reutilizado é `StorageConfig.max_upload_bytes` (default 10 MB no Seed). DMs não consomem quota de org/workspace; registrar como decisão.
- O frontend já tem download binário autenticado: `ApiClient.downloadBlob` (`apps/frontend/src/lib/api/client.ts:144-147`).
- Multipart streaming: o padrão de `files.rs` (`StreamReader` sobre o campo) evita bufferizar o arquivo inteiro.
