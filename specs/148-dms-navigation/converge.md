# Converge — 148: Mensagens diretas na navegação autenticada

- **Data**: 2026-12-03 · **Modo**: append-only (pós-implementação).

## Entregue vs. especificado

| Requisito | Entrega | Evidência |
|---|---|---|
| FR-001 | Botão `href="/dms"` na sidebar `(app)`, entre Arquivos e Notificações, com ícone `MessageCircle` e chave `nav.directMessages` | `apps/frontend/src/routes/(app)/+layout.svelte`; `04-dms-sidebar.png` |
| FR-002 | Rótulo visível quando expandida; `aria-label` apenas quando colapsada | `seed-flow` passo 1c; `04b-dms-sidebar-collapsed.png` |
| FR-003 | Nenhum item, href, badge ou guard existente alterado; apenas a assertion negativa obsoleta ("não há link /dms") foi removida | diff de 12/26 linhas; smoke completo |
| FR-004 | Smoke cobre link, href, clique, URL `/dms`, H1 e axe; sem achados novos | `.specify/validations/148-dms-navigation/evidence.md`; `WCAG 2.2 AA em /dms: sem achados` |

## Desvios e decisões

- A posição escolhida foi após Arquivos e antes de Notificações, conforme o plano.
- O teste existente afirmava que **não** havia link `/dms`; essa assertion foi removida por contradizer o novo comportamento. A assertion do painel de IA falso permaneceu.
- Nenhum backend, migration, contrato, i18n ou arquivo Rust foi alterado.
- Capturas não relacionadas à fatia foram descartadas; apenas `04-dms-sidebar.png`, `04b-dms-sidebar-collapsed.png`, `05-dms-page.png` e `13-sidebar-collapsed.png` foram mantidas.

## ACR independente

- **Rodada 1** (`ACR148`, contexto limpo): `Verdict: correct`, sem blockers.
- Advisories corrigidos: clique colapsado agora navega de `/tasks` para `/dms` (não é no-op), reexpansão determinística sem `count()>0`, assertion de ausência de `aria-label` no estado expandido e captura dedicada `04b-dms-sidebar-collapsed.png`.
- Reexecução do smoke após as correções: **4 passed (2.8m)**, `/dms` sem achados WCAG 2.2 AA.
- CI remoto, ACR pós-push e promoção são `[NV]` até observação ao vivo.
