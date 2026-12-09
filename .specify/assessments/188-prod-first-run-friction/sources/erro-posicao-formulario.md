# Source eixo: erro-posicao-formulario

- **Pergunta**: onde o erro de submit do formulário de membros é renderizado em relação ao botão "Adicionar membro", e há foco/rolagem/associação ao formulário?
- **Responsável**: subagente explore do eixo erro-posicao-formulario; verificação do orquestrador em `MemberManager.svelte:140-249`.
- **Selos**: `[EV]` lido no código em 2026-12-09 (HEAD `2b5eb8d85`); `[INF]` inferência marcada.

## Achados (verificados)

- `[EV]` O erro renderiza no topo da `<section>`, sob o header (`MemberManager.svelte:233-235` — verificado), **antes** da lista de membros (`:240-303`) e **fora/acima** do `<form>` de adição (`:305-379`); o botão "Adicionar membro" está no fim do form (`:376-378`). Na captura S-2 isso se traduz em erro fora do viewport com o botão visível — coerente.
- `[EV]` Associação fraca: `<div role="alert">` sem `id`; nenhum `aria-live` explícito, `aria-describedby`, `aria-invalid`, `tabindex`, `.focus(` ou `scrollIntoView` no arquivo; inputs (`:311,320,337,353,364-372`) sem fiação com o erro.
- `[EV]` `errorMessage` é estado local do componente (`:29`), não da store (`MemberStore.svelte.ts:15-16` só `members`/`isLoading`); limpo em load/assign/remove/submit/troca de contexto (`:72,93,120,157,198,210` — `:157,198,210` verificados) e **não** limpo ao editar inputs (`bind:value`/`bind:checked` sem handler).
- `[EV]` O mesmo slot único serve load, assign, remove e submit — o erro de submit não é específico do formulário; mapeamento 409+`shouldCreateLocalAccount` → `members.accountExistsConflict` (`:174-181`, verificado) = texto da captura.
- `[EV]` Padrão idêntico em `RoleManager.svelte` (erro local, topo de seção, antes de lista/form; grep em `components/rbac/` sem focus/scroll/describedby nos dois).
- `[EV]` Testes: `tests/unit/members.test.ts` cobre validação de form e store, sem render/alerta/foco; nenhum teste referencia `MemberManager`/`accountExistsConflict`; E2E `seed-flow.e2e.ts` só happy-path + axe. Assessments 111/112 não tocaram este componente (grep 0).
- `[INF]` `role="alert"` dá anúncio implícito de live-region, mas a associação é só por proximidade no DOM — insuficiente para o usuário vidente que acabou de clicar no botão no fim do form.

## Destino da NC

- Sem NC própria no intake (achado transversal ao item 3); alimenta a matriz como defeito de UX/a11y do mesmo fluxo, com correção delimitada ao componente.

## Lacunas

- `[NV]` Distância erro→botão em viewport real, retenção de foco e anúncio por leitor de tela não observados em navegador nesta fase; evidência é de código + captura S-2 do operador.
