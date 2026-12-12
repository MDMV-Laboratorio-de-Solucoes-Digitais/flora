# Decision — 201 URLs raw obrigatórias nos embeds de screenshot

**Veredito: go** (emenda de uma frase no bullet do ciclo 218 + correção ao vivo já aplicada nos PRs).

- Incidente: embeds `blob/<branch>/…` no #819 retornaram 404 como imagem (o servidor entrega `text/html`); `raw.githubusercontent.com/<branch>/…` entrega `image/png` 200 — verificado por `curl -sI` nos dois formatos em 2026-12-12.
- Correção aplicada ao vivo antes deste ciclo: 2 embeds no #819, 10 no #820 e os comentários dos #795/#804/#807/#817 migrados para raw (todos `200 image/png`).
- Este ciclo só emenda a prescrição no `AGENTS.md` para o formato que comprovadamente renderiza, fechando a causa-raiz documental.
