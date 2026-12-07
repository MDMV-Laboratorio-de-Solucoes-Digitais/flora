# Feature Specification: Anexos em mensagens diretas

**Feature Branch**: `feature/169-dm-attachments`
**Created**: 2026-12-07
**Status**: Draft
**Input**: gap de anexos em DM (`OBJETIVO.md`/`ROADMAP.md`, auditoria 2026-12-02).

## User Scenarios & Testing

### User Story 1 - Enviar e baixar um anexo em DM (Priority: P1)

Como participante de uma DM, quero anexar um arquivo a uma mensagem que enviei e quero que o outro participante consiga baixá-lo, mantendo o isolamento da conversa.

**Why this priority**: é o último gap explícito do Seed em DMs; hoje só é possível enviar texto.

**Independent Test**: contratos DB criam uma conversa e uma mensagem, anexam um arquivo, listam os metadados, baixam os bytes como o par, rejeitam um não participante e verificam a remoção ao apagar a mensagem.

**Acceptance Scenarios**:

1. **Given** uma mensagem do autor, **When** ele envia um multipart com arquivo, **Then** o anexo é gravado e os metadados aparecem na listagem.
2. **Given** um anexo existente, **When** o outro participante baixa, **Then** recebe os bytes originais com o MIME e o nome.
3. **Given** um usuário fora da conversa, **When** tenta baixar ou anexar, **Then** recebe `403`.
4. **Given** uma mensagem com anexo, **When** o autor a apaga, **Then** a mensagem some e os bytes são removidos best-effort.
5. **Given** um anexo existente, **When** o autor envia outro, **Then** o novo substitui o antigo e o arquivo antigo é removido.

### Edge Cases

- Arquivo vazio ou MIME não permitido: `422`/`415` sem deixar bytes órfãos.
- Mensagem de outro autor: `403`.
- Conversa de outra organização: `404` (tenant).
- Storage indisponível no delete: a mensagem ainda é apagada; a falha é logada.

## Requirements

### Functional Requirements

- **FR-001**: apenas o autor da mensagem anexa; participantes baixam.
- **FR-002**: multipart com um arquivo; nome sanitizado; MIME declarado validado e sniffado; limite `FLORA_STORAGE__MAX_UPLOAD_BYTES`.
- **FR-003**: metadados (nome, MIME, tamanho) na listagem de mensagens.
- **FR-004**: download restrito aos dois participantes, com `Content-Type` e nome.
- **FR-005**: remoção best-effort dos bytes ao apagar a mensagem.
- **FR-006**: novo anexo substitui o anterior e remove o antigo após o commit.

### Non-goals

Múltiplos anexos, preview inline, quota, S3/RustFS.

## Success Criteria

- **SC-001**: gates Rust verdes.
- **SC-002**: contratos DB de anexo verdes em PG18.
- **SC-003**: gates frontend e fluxo `/dms` do e2e verdes.
- **SC-004**: gate autoritativo PASS com os pisos atualizados.
