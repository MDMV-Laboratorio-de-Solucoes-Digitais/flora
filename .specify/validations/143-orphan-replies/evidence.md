# Evidence - 143: Respostas de thread visíveis após exclusão do pai

- **Data**: 2026-12-02 · **Ambiente**: worktree `143-orphan-replies` em `github/dev` (`e866d690`), preview local `127.0.0.1:4173`, API local `127.0.0.1:3000` + Postgres 18 descartável (`127.0.0.1:15442`), seed `dev-seed.sql` + `scripts/dev-smoke-session.sql`.
- **Script da sonda**: `/tmp/orphan-probe.mjs` (Playwright, execução real em Chromium).
- **Captura**: `.specify/validations/143-orphan-replies/captures/orphan-replies.png` (seção de órfãs após excluir o pai).

## Tabela passo -> comando/ação -> saída observada -> PASS/FAIL

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `bun run check` | `4919 FILES 0 ERRORS 0 WARNINGS` | PASS |
| 2 | `bunx eslint` nos arquivos alterados | `No issues found` | PASS |
| 3 | `bun run test:unit -- --run --project server` | `26 files / 117 tests passed` (6 novos casos do helper) | PASS |
| 4 | `bun run build` | `✔ done` | PASS |
| 5 | `document.title` em `/` (após correção do `app.html`) | `"Flora Workspace — código aberto para a sua empresa"` | PASS |
| 6 | Sonda: postar mensagem-pai `probe143 parent …` | mensagem visível | PASS |
| 7 | Sonda: responder na thread (`Responder ao tópico...` + `Responder`) | resposta visível no card do pai | PASS |
| 8 | Sonda: excluir o pai (`Excluir` -> `Confirmar exclusão`) | mensagem-pai removida | PASS |
| 9 | Sonda: verificar `#orphan-replies` | seção visível, título correto, resposta preservada (`li[data-orphan-reply-id]`) | PASS |
| 10 | Sonda: axe-core WCAG 2.2 AA em `/channels` | sem achados | PASS |
| 11 | Reexecução após ajuste da dica da seção | 9/9 PASS novamente | PASS |

Resultado da sonda: **9/9 checks passed** (`PROBE_RC=0`).

## Correção de promoção (ACR do ciclo 142)

- `apps/frontend/src/app.html` mantinha `<title>Flora</title>` antes de `%sveltekit.head%`; o navegador expunha o primeiro título (`document.title = "Flora"`). O fallback foi movido para depois de `%sveltekit.head%`; `document.title` em `/` passou a ser o título da página [EV, sonda passo 5].
- `release.md` do ciclo 142: rollback corrigido para reverter a promoção em `main` (deploy de produção só ocorre em push para `main`).
- `evidence.md` do ciclo 142: nota de correção append-only sobre a linha do título.

## Limitações

- Evidência local; CI/PR/promoção remotos ficam `[NV]` até observação ao vivo.
- A nota de contagem de testes do ciclo 141 foi corrigida (110 -> 111) apenas como drift documental.
