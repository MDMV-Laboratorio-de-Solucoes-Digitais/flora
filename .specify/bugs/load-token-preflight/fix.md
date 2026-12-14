# Bug fix — preflight de token no harness de carga

## Change

`scripts/load/run-seed-load.sh` ganha o passo 6b (após o check de existência do k6, antes de qualquer escrita de resultados): um único `GET /api/v1/workspaces` autenticado com o token do env; não-200 (ou erro de rede) → `die` com exit 2 e mensagem de remint; 200 → linha `token preflight ok (HTTP 200)` e o run segue idêntico ao de antes. `scripts/load/README.md` documenta o comportamento nos dois lugares pertinentes.

## Why this shape

- O endpoint preflightado é o mesmo do cenário k6 — valida exatamente a pré-condição 3 do README (token org-scoped vivo), sem inventar sonda nova.
- Fica **depois** do check do k6 de propósito: no caminho sancionado (runner com k6) o erro de token é a primeira falha possível; e o stub local prova que, reprovado, o k6 nunca é invocado.
- Corpo da resposta nunca é impresso (só o código HTTP), preservando o padrão do fingerprint já existente.

## Preserved

Thresholds, caps, denylist, opt-in e endpoints do harness: intactos (diff é aditivo no wrapper + docs).
