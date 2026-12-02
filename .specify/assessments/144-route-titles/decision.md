# Decision - 144: Título por rota e mailto com destinatário

- **Decided**: 2026-12-02 · **Verdict**: go · **Classificação**: `CORREÇÃO`

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | defeito observável (título da aba) com reprodução e advisory A4 do ACR de promoção |
| Impact | medium | todas as rotas do app; SEO/abas; CTAs abrem email vazio |
| Confidence | high | mudança declarativa (head por rota), sem backend |
| Effort | low | 11 arquivos de rota + `app.html` + 3 mailtos + testes |
| Risk | low | sem backend/contrato; risco de título ausente em rota nova fica coberto por convenção/teste |

## Escopo

- In: títulos por rota, remoção do fallback, mailto com destinatário, assertions no smoke e sonda.
- Out: novos títulos dinâmicos por entidade, i18n de títulos, páginas de erro customizadas.
