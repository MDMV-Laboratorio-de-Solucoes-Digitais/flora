# Problem Definition: Atrito, risco de lockout e lacuna de provisionamento na criação de senhas fortes no Flora

- **Slug**: `137-password-generator-qualification`
- **Created**: 2026-12-01
- **Inputs used**: intake.md | research.md

## Problem Statement

Operadores no First Seed Bootstrap e administradores criando novas contas locais em `/settings` enfrentam rejeições `422`, risco de erro de transcrição/lockout e ausência de fluxo seguro para gerar e atribuir senhas que cumpram a política do Flora (`>=15` caracteres e 4 classes) sem depender de OIDC externo ou SMTP.

## Affected Users & Stakeholders

- **Users**: Operador inicial executando First Seed Bootstrap e administrador de organização provisionando novos membros locais em `/settings`.
- **Stakeholders**: Software Engineer e equipe de segurança/acessibilidade do Flora.

## Goals

- Eliminar erros `422` e atrito na criação de senhas fortes válidas no Bootstrap e na criação de contas de usuários.
- Garantir entropia criptográfica uniforme e compatibilidade integral com `PasswordService::validate_password`.
- Prevenir *account takeover*, envenenamento do cofre do admin, vazamento em leitores de tela e lockout acidental no bootstrap one-shot.

## Non-Goals

- Não implementar servidor SMTP transacional nem links de convite por e-mail nesta etapa (`DEFER`).
- Não adicionar migration SQL para `must_change_password` ou alteração de senha self-service fora de criação/bootstrap (`DEFER`).
- Não substituir OIDC nem Passkeys/WebAuthn (`ADR-0008`).

## Success Metrics

- 100% das senhas geradas aceitas por `isValidFloraPassword` e `PasswordService::validate_password` + `POST /api/v1/auth/password/login` `200 OK` (baseline: geração manual propensa a `422`).
- `0` violações `axe-core` WCAG 2.2 AA nas superfícies Bootstrap e Configurações/Membros (baseline: 16/16 pontos existentes).
- `100%` de rejeição `409 Conflict` ao tentar enviar senha para usuário já existente em `POST /api/v1/roles/members` (baseline: endpoint não aceitava senha).

## Cost of Inaction

- Operadores continuam bloqueados no First Seed Bootstrap ou escolhendo senhas previsíveis para contornar a política de 4 classes; administradores em ambientes self-hosted sem OIDC ficam impedidos de criar usuários locais com senha pela interface.

## Open Questions

- [NEEDS CLARIFICATION: Confirmar se `must_change_password` para usuários criados pelo admin entra como item `DEFER` de Fase 2 no roadmap/INBOX.]
