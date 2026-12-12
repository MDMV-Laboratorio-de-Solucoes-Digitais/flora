# Decision — 197 eventos de auditoria de autenticação

**Veredito: go** (backend conforme shape.md; persistência/OTLP e UI são follow-ups).

- Fecha o advisory de auditoria da ACR #801 e dá matéria-prima estruturada ao gap de observabilidade do ROADMAP (P1), com prova contratual da contagem.
- Critério 80/20 (Anexo F): candidato `AUDIT-215a` IMPLEMENTAÇÃO, 3 × 5 × 2 × 5 × 5 = **750/3125**. Derrotados: import JSON de tarefas (162 — esforço/risco altos, ciclo próprio), axe login/dark (GOV bloqueado pelo teto após o 214), tuning de timeout do e2e (1 cancelamento isolado em medianas ~11m — sem base para mexer em timeout, o que seria enfraquecimento-adjacente proibido).
- Risco contido: logs `info!` com campos primitivos (sem PII além de user_id já presente em logs), respostas de erro byte-idênticas, um campo aditivo em resposta de sucesso.
