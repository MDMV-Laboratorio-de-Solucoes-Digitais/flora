# Evidence — 219 URLs raw obrigatórias nos embeds de screenshot (spec 201)

- Base: `github/dev@9660de684`; branch `docs/219-raw-screenshot-urls`; data: 2026-12-12.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Diagnóstico do 404 no #819 (`curl -sI` nos dois formatos) | `blob/dev/…` ⇒ `200 text/html` (quebra como `<img>`); `raw.githubusercontent.com/…/dev/…` ⇒ `200 image/png` | PASS |
| 1 | Correção ao vivo das URLs (script via `gh`) | #819: 2 embeds migrados; #820: 10 migrados; comentários #795/#804/#807/#817 corrigidos via API PATCH — verificação por releitura dos corpos | PASS |
| 2 | `curl -sI` em amostras raw pós-correção | `200` + `content-type: image/png` nas amostras do #820 | PASS |
| 3 | Emenda normativa no AGENTS.md | bullet prescreve raw e proíbe blob, com a razão do incidente | PASS |
| 4 | CI + ACR deste PR | [NV] até o PR | PENDING |
