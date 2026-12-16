# Feature Specification: 228 — Settings: criar organização e workspace com retorno real

**Feature Branch**: `feature/228-settings-create-org-workspace`

**Created**: 2026-12-16

**Status**: Draft

**Input**: User description: "Corrigir formulários de criação de organização e workspace em Settings: enviar slug no POST de organização e exibir sucesso/erro ao usuário" (origem: assess `settings-create-org-workspace`, `Verdict: go`, opção B)

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Criar organização pela tela de configurações (Priority: P1)

Um membro na tela de configurações preenche o nome da organização (com um identificador de slug derivado e editável) e clica em "Criar". O pedido é aceito pelo serviço e a tela mostra "Organização criada: <nome>"; se o serviço recusar, a tela mostra a mensagem traduzida do motivo.

**Why this priority**: hoje esse clique é sempre rejeitado e o usuário não vê nada (o corpo enviado não atende ao contrato do endpoint e a falha é descartada).

**Independent Test**: teste de componente com fetch stubado: clique envia `{name, slug}`; resposta 201 mostra a mensagem de sucesso e limpa os campos; resposta 422 mostra a mensagem de erro traduzida.

**Acceptance Scenarios**:

1. **Given** o formulário de organização com nome `Acme`, **When** o usuário clica em "Criar", **Then** o pedido é enviado com `name` e um `slug` não vazio derivado do nome, e em 201 aparece "Organização criada: Acme" com os campos limpos.
2. **Given** o serviço respondendo 422/409, **When** o usuário clica em "Criar", **Then** a mensagem de erro traduzida aparece ao lado do formulário (nunca silêncio).
3. **Given** o campo de nome vazio, **When** a tela renderiza, **Then** o botão "Criar" está desabilitado.

---

### User Story 2 - Criar workspace com retorno visível (Priority: P2)

Um membro preenche o nome do workspace e clica em "Criar". Em sucesso, a tela mostra uma confirmação e limpa o campo; em falha, mostra a mensagem traduzida do motivo.

**Why this priority**: hoje só o campo esvaziar indica sucesso e qualquer erro fica invisível (só no console), então "não fez nada" é indistinguível de falha.

**Independent Test**: teste de componente com fetch stubado: 201 mostra confirmação e limpa o campo; 403 mostra a mensagem traduzida.

**Acceptance Scenarios**:

1. **Given** nome válido, **When** clico em "Criar", **Then** em 201 aparece a confirmação e o campo é limpo.
2. **Given** o serviço respondendo 403/400, **When** clico em "Criar", **Then** a mensagem de erro traduzida aparece (nunca silêncio).
3. **Given** nome vazio, **Then** o botão está desabilitado.

---

### Edge Cases

- Slug: nome com acentos/espaços/maiúsculas → slug normalizado (minúsculo, hífens, sem acento), editável antes de enviar; slug vazio não é enviado.
- Sessão sem organização selecionada: o erro do serviço (400/403) passa a ser exibido no formulário do workspace.
- Falha de rede: mensagem traduzida do fallback da operação via `apiErrorMessage` (o erro de fetch não carrega status do backend).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O formulário de organização em settings MUST enviar `{name, slug}` ao endpoint existente `POST /api/v1/organizations` (mesmo contrato do fluxo canônico de `select-org`).
- **FR-002**: O slug MUST ser derivado do nome (normalização para minúsculas, sem acentos, espaços → hífen) e MUST ser visível e editável; o botão MUST ficar desabilitado com nome ou slug vazios.
- **FR-003**: Falhas de criação (organização e workspace) MUST ser exibidas ao usuário como mensagem traduzida em PT-BR via `apiErrorMessage` com fallback por operação.
- **FR-004**: Sucesso de criação MUST ser exibido (mensagem para organização e workspace) e MUST limpar os campos correspondentes.
- **FR-005**: O botão "Criar" MUST ficar desabilitado enquanto a submissão está em andamento (guarda existente preservada).
- **FR-006**: O comportamento MUST ser coberto por testes de componente no projeto de browser (headless) para os caminhos sucesso e erro dos dois formulários.

### Key Entities

- Organização (`name`, `slug`) e Workspace (`name`) — entidades já existentes na API; nenhum contrato novo.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Testes de componente dos dois formulários passam cobrindo sucesso e erro (4 cenários+).
- **SC-002**: `bun run check` 0 erros/0 avisos, `bun run lint` OK e a suíte `server` (required) permanece verde.
- **SC-003**: Em staging, clicar "Criar" resulta em mensagem de sucesso ou erro traduzido em 100% dos casos (verificação do operador pós-deploy).

## Assumptions

- O endpoint de organização continuará exigindo `slug` (contrato atual); nenhuma mudança de backend é necessária.
- Não existe lista reativa de workspaces neste componente: a "atualização de lista" da opção B cai para a opção A (mensagem de sucesso), conforme `Assumptions to Validate` #2 do conceito.
