# Decision — 192 UI de troca forçada de senha

**Veredito: go** (frontend v1 conforme shape.md; troca voluntária em settings e revogação de sessões são follow-ups registrados).

- Fecha o follow-up nomeado da spec 191/#795: sem esta UI o flag é inerte no browser — o consumidor real do controle é o usuário provisionado no navegador.
- Critério 80/20 (Anexo F): candidato `UI-210a` IMPLEMENTAÇÃO, 4 × 4 × 3 × 3 × 4 = **576/3125**. Derrotado: revogação de sessões pós-rotação (3 × 4 × 2 × 4 × 4 = 384 — só importa depois que a UI faz o usuário rotacionar).
- Risco contido: mudança só no frontend, aditiva (flag default false; OIDC/bootstrap intactos), backend da spec 191 já em produção.
