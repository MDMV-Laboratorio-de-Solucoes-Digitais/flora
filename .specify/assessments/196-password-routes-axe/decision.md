# Decision — 196 axe nas rotas de senha

**Veredito: go** (teste e2e novo conforme shape.md; nenhuma mudança de produto salvo achado real do axe).

- Fecha o `[NV]` de a11y herdado dos ciclos 210–213 no ponto exato do falso-negativo demonstrado (gate existe, superfícies de senha fora dele).
- Critério 80/20 (Anexo F): candidato `AXE-214a` GOVERNANÇA — elegível por corrigir falso-verde demonstrável (auditoria existente que nunca alcança as rotas novas); 3 × 4 × 2 × 3 × 5 = **360/3125**. Teto de governança respeitado (último GOV nos ciclos 206/207; desde então CORREÇÃO/IMPLEMENTAÇÃO).
- Risco contido: mudança só de teste (1 arquivo novo); se o axe achar violação real, a correção entra mínima e evidenciada ou volta como achado ao PR.
