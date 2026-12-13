# Checklist — 220 pool-direct sessions

- [ ] Trait sem os 6 métodos pool-direct; impl e service idem (grep zero em *.rs)
- [ ] Caminhos vivos intactos (create/find_by_jti/revoke*/except_jti/_in_tx)
- [ ] Asserção do contrato de rotação via query direta, mesmo fato provado
- [ ] cargo fmt/clippy/test workspace verdes (não-DB)
- [ ] Leg DB auth verde em PG18 descartável
- [ ] Oráculo PASS (170); nenhum piso/migration/probe tocado
