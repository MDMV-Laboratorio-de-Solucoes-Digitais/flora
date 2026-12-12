# Decision — 205 responsável no import pela UI

**Veredito: go** (frontend conforme shape.md; nenhum arquivo backend muda).

- Fecha o `[NV]` "UI para informar o campo" deixado pela spec 204, reusando o plumbing de membros já presente na página.
- Critério 80/20 (Anexo F): candidato `IMP-223a` IMPLEMENTAÇÃO, 3 × 4 × 3 × 4 × 4 = **576/3125** (maior placar da abertura; export-paridade morreu na inspeção — o export já emite a coluna; axe `?error=` é GOV e o teto 1/5 veda até o ciclo 225).
- Risco contido: transformação client-side aditiva sobre payload já parseado; backend e CSV intocados; screenshots obrigatórios (regra dos ciclos 218/219).
