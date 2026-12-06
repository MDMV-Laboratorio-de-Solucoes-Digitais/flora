# Feature Specification: Corrigir flake WCAG no e2e do /dms

**Feature Branch**: `feature/164-wcag-e2e-settle`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Falso-vermelho advisory — audit axe amostra a transição de 150ms do botão submit em vez do estado final conforme.

## User Scenarios & Testing

### User Story 1 - Auditoria WCAG roda sobre UI estabilizada (Priority: P1)

Como mantenedora do e2e, quero que toda varredura axe aconteça depois das animações terminarem, para que o sinal `wcag-axe` meça o estado final da UI (onde o contraste é conforme), não um frame intermediário.

**Why this priority**: o job advisory já falhou uma vez nesse ponto (run 47620702153) e passou no mesmo head em outro run — sinal intermitente não protege nada.

**Independent Test**: seed-flow local completo verde, incluindo o audit `/dms (conversation selected)` logo após `fill` habilitar o botão.

**Acceptance Scenarios**:

1. **Given** o composer acabou de ser preenchido (botão em transição disabled→enabled), **When** `auditAccessibility` roda, **Then** ele aguarda as animações terminarem antes de analisar.
2. **Given** qualquer outro call site do helper, **When** roda, **Then** o mesmo comportamento vale (helper, não call site).

### Edge Cases

- Páginas sem animações: `settleAnimations` resolve de imediato (animations finished + 2×rAF).
- Porta alternativa local: a checagem de login usa `E2E_API_ORIGIN` com default `:3000` — CI inalterado.

## Requirements

### Functional Requirements

- **FR-001**: `auditAccessibility` MUST aguardar `settleAnimations(page)` antes de invocar o Axe.
- **FR-002**: A URL de login de checagem no seed-flow MUST derivar de `E2E_API_ORIGIN` (default `http://127.0.0.1:3000`), sem mudar o comportamento no CI.
- **FR-003**: Nenhum token/cor/componente de produto muda (contraste real já é conforme: 5,87:1 habilitado).

### Non-goals

Redesenho visual do composer, `reducedMotion` no harness, waits adicionais além da estabilização.

## Success Criteria

- **SC-001**: seed-flow local verde (porta alternativa 3100) incluindo todos os 23 audits.
- **SC-002**: `e2e-browser` remoto SUCCESS nos eventos push e pull_request do PR.
- **SC-003**: Gates de frontend (`check`, `lint`, unit server) verdes.
