# Concept: Lixeira enxuta na sidebar de canais

- **Slug**: 189-channel-restore-ui
- **Created**: 2026-12-09
- **Recommended option**: A — Ramo gated na listagem + seção na sidebar

## Options

### Option A — Ramo gated na listagem + seção na sidebar (menor viável completa)

- **Sketch**: A listagem de canais do workspace ganha um ramo de excluídos (`deleted=true`) que exige a mesma permissão do restore e devolve os soft-deleted com `deleted_at`, mais recentes primeiro. Na página de canais, quem tem a permissão vê uma seção discreta "Canais excluídos" abaixo da lista, com nome, data e botão Restaurar; um clique chama o endpoint existente e o canal volta à lista normal na hora.
- **Appetite**: small (budget) — leitura gated no backend + contrato novo em lockstep; frontend na página existente.
- **Trade-offs**: reusa guardas e semântica do 187; a descoberta mora onde o delete acontece. Perde: purga segue fora; quem não tem a permissão não vê nada (correto por desenho).
- **Rabbit holes**: vazar excluídos por ramo sem gate (mitigado: mesmo `ensure_any_permission_in_tx`); piso mexido sem lockstep (oracle+workflow no mesmo PR).

### Option B — Seção de administração em `/settings`

- **Sketch**: Mesma listagem gated, mas a descoberta/restauração moram numa seção de settings em vez da sidebar de canais.
- **Appetite**: small.
- **Trade-offs**: settings já concentra admin (membros/papéis), mas o arrependimento nasce na página de canais — custo de descoberta maior exatamente no momento de necessidade.
- **Rabbit holes**: duplicar contexto de workspace (settings é org-scoped, canais são workspace-scoped; exigiria seletor de workspace na seção).

### Option C — Só toast "Desfazer" pós-delete

- **Sketch**: Após apagar, um toast temporário com ação Restaurar chama o endpoint existente; nenhuma listagem nova.
- **Appetite**: small.
- **Trade-offs**: zero backend novo; mas a janela expira e o problema original (descoberta posterior) permanece — não fecha o follow-up nomeado.
- **Rabbit holes**: toast com reload de lista e concorrência de sessão; falsa sensação de recuperação permanente.

## Recommendation

Opção **A**: fecha o follow-up do 187 no lugar onde o erro acontece, com exposição zero para quem não pode restaurar (gate idêntico ao do restore, seção oculta sem permissão) e nenhuma superfície de escrita nova.

## Out of Scope (for the recommended option)

- Purga física/retenção automática de excluídos.
- Restore em massa e lixeira cross-workspace/org.
- Qualquer mudança no POST restore ou no DELETE (187).

## Assumptions to Validate

- `[EV código]` O ramo gated reutiliza membership + `ensure_any_permission_in_tx` já usados em `list_channels`/`restore_channel` sem nova abstração.
- `[NV]` A sidebar comporta a seção sem poluir a lista ativa em workspaces com muitos excluídos (cap/ordenação por `deleted_at` desc; validar no E2E/roadmap).
