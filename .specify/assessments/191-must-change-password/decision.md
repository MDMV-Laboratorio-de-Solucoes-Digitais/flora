# Decision — 191 must_change_password

**Veredito: go** (backend v1 conforme shape.md; UI de troca forçada e revogação de sessões antigas como follow-ups registrados).

- Fecha o DEFER-1 do INBOX lights-out com consumidor executável (usuários provisionados por admin) e regressão contratual no leg `auth`.
- Risco contido: coluna com default false (usuários existentes intactos), endpoint autenticado aditivo, nenhuma mudança no fluxo OIDC.
