# Feature Specification: 181 — permissões em canais/mensagens e arquivos

**Feature Branch**: `feature/181-channel-file-permissions`
**Created**: 2026-12-08
**Status**: Draft
**Input**: follow-up nomeado nos ciclos 177/178; assessment 181.

## User Scenarios & Testing

### US1 - Viewer não escreve em canais nem sobe arquivos (P1)

Como administrador, quero que um papel somente-leitura receba 403 ao
criar canal, postar/editar/apagar mensagem e enviar arquivo.

### US2 - Member mantém os fluxos normais (P1)

Como membro padrão do seed (ChannelWrite/MessageWrite/FileWrite),
continuo criando canais, postando, editando as minhas mensagens e
enviando arquivos; apagar mensagem própria exige `message:delete` ou
admin; apagar arquivo próprio segue permitido ao dono.

### US3 - Admin modera (P1)

Como admin (`workspace:admin`/`org:admin` ou `*`), posso apagar a
mensagem ou o arquivo de outro usuário.

**Acceptance Scenarios**:

1. Given Viewer, when cria canal/post/edit/delete mensagem/upload, then 403.
2. Given Member, when cria canal e posta mensagem, then sucesso.
3. Given autor sem `message:edit`, when edita a própria mensagem, then 403.
4. Given autor sem `message:delete` nem admin, when apaga a própria, then 403.
5. Given admin, when apaga mensagem/arquivo de terceiro, then sucesso.
6. Given não-autor sem admin, when edita/apaga mensagem alheia, then 403 (regra atual).
7. Given Viewer via WebSocket (`SendMessage`), when posta, then erro
  `FORBIDDEN` e nenhuma mensagem persistida (provado por contrato de
  socket real em `contract::websocket`, com servidor efêmero em processo).

## Requirements

- FR-001: create_channel exige `channel:write|workspace:admin|org:admin`.
- FR-002: post_message exige `message:write|channel:write|workspace:admin|org:admin`.
- FR-003: edit_message mantém a checagem de autoria e exige
  `message:edit|message:write|workspace:admin|org:admin`.
- FR-004: delete_message exige `message:delete|workspace:admin|org:admin`;
  não-autor só deleta se tiver uma dessas permissões (bypass de moderação).
- FR-005: upload (multipart e metadata) exige `file:write|workspace:admin|org:admin`.
- FR-006: delete_file permite dono (regra atual) ou quem tem
  `file:delete|workspace:admin|org:admin`.
- FR-007: contratos novos provam as matrizes de mensagens e arquivos;
  floors messaging 11->12, files 8->9 e websocket 9->10 (total 135); nenhum papel do seed muda.
- FR-008: o caminho WebSocket de postagem (`SendMessage`) exige a mesma
  lista de `message:write`, negando com erro `FORBIDDEN/Insufficient
  permissions` (fechamento do resíduo M1 da ACR sobre o head inicial).
- Fora de escopo: UI permission-aware (expor permissões ao frontend).

## Success Criteria

- Contratos messaging/files verdes em PG18 local e no CI do PR.
- `check_gate_integrity.py` PASS com floors atualizados.
