# Idea Intake: Gerador de senhas fortes válidas com acionamento direto na criação de usuários e bootstrap

- **Slug**: `137-password-generator-qualification`
- **Created**: 2026-12-01
- **Source**: Imposição de produto do Software Engineer + falha operacional observada em produção (`founder@mdmv.com.br` no First Seed Bootstrap)
- **Type**: new-capability

## Idea (as captured)

> Gerador de senhas fortes válidas para o Flora, com botão acionável direto da página de criação de usuários/contas (ou no bootstrap, quando estiver ativo)

## Restated

Disponibilizar um gerador de senhas fortes válidas acionável por botão diretamente na interface de criação de usuários/contas e na tela de First Seed Bootstrap do Flora, qualificando legitimamente viabilidade, segurança, UX, acessibilidade e alternativas antes da execução.

## Origin & Context

- **Raised by**: Software Engineer (MDMV / Flora).
- **Trigger**: Atrito real ao criar senha válida para `founder@mdmv.com.br` em `https://flora.mdmv.qzz.io/` sob a política de senha forte do backend (`>=15` caracteres e 4 classes), somado à necessidade de provisionar novos usuários locais sem depender de OIDC externo.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: O gerador deve executar no cliente (WebCrypto) ou em endpoint dedicado no servidor?]
- [NEEDS CLARIFICATION: Qual formato maximiza entropia, compatibilidade com `PasswordService::validate_password` e segurança operacional em shells/dotenv/clipboard?]
- [NEEDS CLARIFICATION: Como evitar *account takeover* quando `POST /api/v1/roles/members` recebe senha para um e-mail já cadastrado?]
- [NEEDS CLARIFICATION: Como evitar envenenamento do gerenciador de senhas do administrador em `/settings` e lockout irreversível no bootstrap one-shot?]
