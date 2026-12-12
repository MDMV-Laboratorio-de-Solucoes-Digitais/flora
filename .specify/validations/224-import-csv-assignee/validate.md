# Validate — 224 responsável no import CSV (spec 206) (R4)

**Veredito: aprovado** (paridade JSON×CSV provada nos dois níveis).

- [x] FR-001: campo inválido ⇒ 422 `assignee_id must be a valid UUID` sem criar (fase nova do contrato, assert de ausência no banco).
- [x] FR-002: sem coluna + form ⇒ persistido com o responsável (contrato + e2e com assert no banco); célula explícita/inválida seguem a spec 204 (contratos pré-existentes verdes sem afrouxamento).
- [x] FR-003: guardas/notify herdados do mesmo ponto de resolução da spec 204 (diff mostra só o braço multipart + o `.or(form)`).
- [x] FR-004: UI anexa o campo só com seletor preenchido; handler JSON sem diff; nenhuma chave i18n nova.
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Outros formatos de default (ex.: CSV via API sem form field segue exigindo a coluna, por desenho); persistência de auditoria (ciclo futuro).
