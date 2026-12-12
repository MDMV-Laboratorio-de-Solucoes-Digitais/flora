# Decision — 207 axe nas variantes ?error= do login

**Veredito: go** (teste e2e conforme shape.md; nenhum código de produto muda).

- Elegível como GOVERNANÇA: corrige uma alegação de cobertura incompleta demonstrável (variantes de erro do login entregues na spec 213 sem auditoria) — mesma linha das specs 196/202.
- Critério 80/20 (Anexo F): candidato `GOV-225a` GOVERNANÇA, 3 × 5 × 2 × 4 × 5 = **600/3125**; teto 1 GOV/5 respeitado (último GOV = ciclo 220, distância 5).
- Risco contido: caso sessionless sem rotação de sessão; arquivo tardio já endurecido nos ciclos 221–224.
