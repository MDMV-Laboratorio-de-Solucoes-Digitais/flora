# Decision — 202 axe do login público e do dark mode das rotas de senha

**Veredito: go** (só teste, nenhum produto; se o axe encontrar violação real, correção mínima entra no mesmo PR com evidência).

- Fecha os dois `[NV]` de cobertura remanescentes nomeados nos ciclos 214/218 sob o mesmo gate existente.
- Critério 80/20 (Anexo F): candidato `AXE2-220a` GOVERNANÇA (falso-negativo demonstrável: superfícies existentes fora do gate), 2 × 5 × 2 × 4 × 5 = **400/3125**. Teto GOV respeitado (último GOV no ciclo 214; 215–219 foram IMPL/CORREÇÃO).
- Risco contido: um arquivo de teste; contextos isolados por teste; nenhuma ordem de suite alterada para arquivos seguintes.
