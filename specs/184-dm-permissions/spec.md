# Feature Specification: 184 — permissões em mensagens diretas

**Feature Branch**: `feature/184-dm-permissions`
**Created**: 2026-12-09
**Status**: Draft
**Input**: follow-up nomeado no ciclo 183 (gating de UI para DMs); assessment 184.

## User Scenarios & Testing

### US1 - Viewer participante não escreve em DM (P1)

Como membro somente-leitura participante de uma conversa, recebo 403 ao
postar, editar ou apagar a própria mensagem e ao anexar arquivo; leituras
seguem funcionando.

### US2 - Member mantém o fluxo (P1)

Como Member do seed (MessageWrite/FileWrite), continuo postando,
editando as minhas mensagens e anexando; apagar a própria exige
`message:delete` ou admin (mesmo regime dos canais).

**Acceptance Scenarios**:

1. Given Viewer participante, when posta DM, then 403 e nada persiste.
2. Given Viewer participante, when edita/apaga a própria DM ou anexa, then 403.
3. Given Member, when posta e edita a própria, then sucesso.
4. Given autor sem `message:delete`/admin, when apaga a própria, then 403.
5. Given peer não-autor, when edita/apaga a mensagem do outro, then 403 de autoria (inalterado).
6. Given admin participante, when posta/edita/apaga/anexa, then sucesso.

## Requirements

- FR-001: post_message de DM exige `message:write|channel:write|workspace:admin|org:admin` (após participante e validação de conteúdo, antes do insert).
- FR-002: edit exige autoria (inalterado) + `message:edit|message:write|workspace:admin|org:admin`.
- FR-003: delete exige autoria (inalterado) + `message:delete|workspace:admin|org:admin`; sem bypass de moderação para o peer.
- FR-004: upload de anexo exige autoria (inalterado) + `file:write|workspace:admin|org:admin`, antes de estagiar bytes.
- FR-005: leituras e mark_read inalterados (participante/membership).
- FR-006: contrato DB novo prova a matriz; floor dms 23->24 (total 137); fixtures de contrato DM ganham as permissões canônicas de produção.
- FR-007: UI de DMs oculta composer/attach/edit/delete exatamente pelas mesmas listas (via PermissionStore, ciclo 183).

## Success Criteria

- Contratos dms verdes em PG18 local e no CI do PR; frontend check/lint/Vitest server verdes; `check_gate_integrity.py` PASS (137).
