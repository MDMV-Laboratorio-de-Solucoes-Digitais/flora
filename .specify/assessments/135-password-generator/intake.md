# Intake — 135: Gerador de Senhas Fortes e Provisionamento Local

- **Data:** 2026-12-01
- **Origem:** Imposição `GO` do Software Engineer + necessidade operacional observada em produção (`founder@mdmv.com.br` sem fluxo rápido de geração de senha válida conforme política ≥15 chars / 4 classes do Flora).
- **Superfícies-alvo:**
  1. First Seed Bootstrap (`apps/frontend/src/routes/(auth)/+page.svelte`).
  2. Criação de usuário/membro em Configurações (`apps/frontend/src/lib/components/rbac/MemberManager.svelte` + `POST /api/v1/roles/members`).
- **Critério de entrada R1:** Qualificar tecnicamente e do ponto de vista de segurança, UX e WCAG 2.2 AA antes de qualquer alteração de código.
