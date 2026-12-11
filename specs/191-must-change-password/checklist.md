# Checklist — 191 must_change_password

- [ ] FR-001 Migration aplicada em DB fresco (contratos rodam do zero)
- [ ] FR-002 Provisionado nasce com flag; OIDC/bootstrap nascem sem flag
- [ ] FR-003/004 Login sinaliza; endpoint exige sessão
- [ ] FR-005 Errada → 401; fraca → 422 (sem oracle)
- [ ] FR-006 Troca grava hash novo e limpa flag atomicamente
- [ ] FR-007 Leg auth verde com o contrato novo; piso lockstep nos 3 lugares
