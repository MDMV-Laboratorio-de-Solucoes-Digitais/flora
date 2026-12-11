# Decision — 195 401 de sessão expirada no form de senha

**Veredito: go** (fluxo de bug enxuto conforme shape.md; comportamento preservado declarado no intake).

- Fecha o advisory determinístico repetido em três ACRs (#798/#801/#804) com a correção mínima no ponto único do form compartilhado (cobre forçado e voluntário).
- Critério 80/20 (Anexo F): candidato `EXPIRED-213a` CORREÇÃO, 3 × 4 × 2 × 4 × 4 = **384/3125**. Derrotado: axe dedicado às rotas de senha (288).
- Risco contido: discriminação por código já emitido pelo backend hoje (handler vs extractor verificados em código); nenhum formato de fio muda.
