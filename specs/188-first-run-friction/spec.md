# Feature Specification: 188 — primeiro uso sem atrito (tema do sistema, org única, recriar membro)

**Feature Branch**: `feature/188-first-run-friction`
**Created**: 2026-12-09
**Status**: Draft
**Input**: assessment `188-prod-first-run-friction` (`Verdict: go`, R1); relato de produção do operador.
**Supersede**: exclusão do modo `system` (121) e premissa de seleção sempre manual de organização (007/008) — registradas no `decision.md` do assessment. O `409` anti-takeover (135) permanece intacto.

## User Scenarios & Testing

### US1 - Primeira abertura segue o tema do sistema (P1)

Como visitante sem preferência salva, abro o Flora com o tema do meu sistema operacional; se trocar o tema do SO, a tela acompanha — até eu escolher Claro ou Escuro manualmente.

### US2 - Uma só organização entra automaticamente (P1)

Como usuário com exatamente uma organização, chego à tela inicial sem clicar em nada; com zero ou várias, vejo a tela de seleção como hoje, e criar/trocar continua visível.

### US3 - Recriar membro removido sem caça ao erro (P1)

Como admin, ao readmitir uma conta existente com "criar nova conta" marcado, vejo o erro junto ao botão que cliquei e posso reutilizar a conta existente em uma ação, sabendo que a senha antiga não mudou.

**Acceptance Scenarios**:

1. Given SO escuro e nenhum `flora.theme` salvo, when carrego qualquer página, then tema escuro já na primeira pintura (sem flash claro→escuro).
2. Given SO escuro e preferência salva `light`, when carrego, then tema claro (escolha manual sempre vence o SO); simétrico para `dark` com SO claro.
3. Given preferência `system` (ou ausente) salva/existente, when o SO muda de tema sem reload, then o tema efetivo acompanha.
4. Given `localStorage` bloqueado/SSR, when resolvo o tema, then resolvo por mídia → classe do root → claro, sem erro.
5. Given login de usuário com exatamente 1 organização, when `/select-org` carrega a lista, then seleciona essa organização pelo endpoint existente e navega para `/tasks` sem clique; Given 0 ou ≥2, then seleção manual como hoje.
6. Given falha transitória na auto-seleção (rede/sessão), when tento, then permaneço em `/select-org` com erro legível e a lista clicável (sem loop de tentativas).
7. Given e-mail de conta existente com "criar nova conta" marcado ao enviar, when o backend responde 409, then o erro aparece dentro do formulário logo acima do botão, recebe foco, e a ação "adicionar conta existente" aparece; ao acioná-la, envia sem senha e readmite (201), deixando a credencial existente intocada.
8. Given erro de load/assign/revoke (não-submit), then continua no topo da seção como hoje; editar e-mail ou o toggle limpa o erro de submit.

## Requirements

- FR-001 (tema `system` como padrão): a resolução (`theme.ts` + bootstrap pré-pintura em `app.html`) passa a aceitar valor persistido `system`; ausência de valor resolve pelo tema do SO; `light`/`dark` salvos vencem; mudança do SO ao vivo atualiza o tema efetivo enquanto a preferência for `system`/ausente; resiliência SSR/storage bloqueado preservada (mídia → `.dark` do root → claro).
- FR-002 (seletor de três opções): `ThemeSelector` exibe Claro/Escuro/Sistema em pt-BR, `aria-pressed` coerente com a **preferência** (não com o tema efetivo), status `aria-live` descrevendo preferência + tema efetivo.
- FR-003 (auto-seleção de org única): somente-frontend; dispara uma vez após load bem-sucedido com exatamente 1 organização e nenhuma `organizationId` vigente, reutilizando `POST /auth/select-organization`; falha mantém a página manual com erro; seção criar/trocar segue visível.
- FR-004 (erro de submit junto à ação): erro de envio de membro renderiza dentro do `<form>`, acima do botão, com `id`, `role="alert"`, `tabindex="-1"` e foco ao falhar; campo e-mail recebe `aria-describedby` enquanto o erro existir; limpeza ao editar e-mail/toggle; demais erros seguem no topo da seção.
- FR-005 (reuso em uma ação): no conflito conta-existente com criação marcada, botão explícito desmarca a criação, limpa a senha digitada/gerada e reenvia sem senha; texto acompanha esclarecendo que a senha da conta existente não é alterada.
- FR-006 (TDD, E2E e gates): testes unitários novos primeiro (RED→GREEN) para resolução de tema `system`, helper de auto-seleção e mapeamento do fluxo de erro/reuso; `seed-flow.e2e.ts` atualizado para auto-seleção e para o estado de erro de membro, com axe WCAG 2.2 AA sem achados; gates do repo verdes.

## Out of Scope

- Reset de senha por admin, deleção/desativação de contas por admin, "esqueci minha senha".
- `must_change_password` no primeiro login (Phase 2 de 135).
- Qualquer mudança em `flora-api`/`flora-core`, migrations, pisos DB ou endpoints (o `409` anti-takeover não muda).
- Preferência de tema persistida no servidor.

## Assumptions

- `matchMedia('(prefers-color-scheme: dark)')` pertence ao floor "widely available" do frontend (`apps/frontend/AGENTS.md`); sem mídia disponível, vale a cadeia legada.
- "Sistema" persistido explicitamente (FR-002) é distinto de ausência, mas resolve igual; a escolha manual posterior sobrescreve ambos.
- A conta reutilizada mantém a senha antiga utilizável pela pessoa real — hipótese `[NV]` do assessment; se falsa em uso, o reset (fora de escopo) volta como ciclo próprio.

## Success Criteria

- SC-001: SO escuro + sem valor salvo ⇒ escuro na primeira pintura; preferência salva vence o SO nos dois sentidos (critérios 1–3); suíte `theme.test.ts` RED→GREEN.
- SC-002: usuário com 1 org chega a `/tasks` sem clique; 0/≥2 orgs mantêm o fluxo manual atual.
- SC-003: submit em conflito mostra erro sem rolagem a partir do botão, com foco no alerta; ação de reuso readmite em 1 clique sem alterar a credencial.
- SC-004: `bun run check`/`lint`/`build` + Vitest `server` verdes; gates Rust inalterados (`check_gate_integrity.py`, `check_deploy_workflows.py`); axe sem achados nos fluxos tocados.
