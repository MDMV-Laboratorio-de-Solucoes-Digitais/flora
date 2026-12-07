# Define - 169

## Requisitos funcionais

- **FR-001**: só o autor da mensagem pode anexar (`403` para outro participante; `404` para mensagem ausente/cross-tenant).
- **FR-002**: o anexo MUST aceitar multipart com um campo de arquivo; nome sanitizado, MIME declarado validado e sniffado, tamanho limitado por `FLORA_STORAGE__MAX_UPLOAD_BYTES`.
- **FR-003**: a listagem de mensagens MUST expor metadados do anexo (nome, MIME, tamanho) sem N+1.
- **FR-004**: o download MUST ser permitido apenas aos dois participantes da conversa, servindo os bytes com `Content-Type` e nome do anexo.
- **FR-005**: apagar a mensagem MUST remover os bytes do storage best-effort, sem falhar a operação principal.
- **FR-006**: anexar de novo MUST substituir o anexo anterior (o arquivo antigo é removido após o commit).

## Não-objetivos

Múltiplos anexos, preview inline, quota de DMs, S3/RustFS, notificação.

## Critérios de sucesso

- **SC-001**: `cargo fmt`/`clippy`/`test --workspace` verdes.
- **SC-002**: contratos DB novos de anexo (upload/list/download cross-tenant/remoção) verdes em PG18.
- **SC-003**: `bun run check`/`lint`/unit server e o fluxo `/dms` do `seed-flow.e2e.ts` verdes.
- **SC-004**: `check_gate_integrity.py` PASS com os novos pisos.
