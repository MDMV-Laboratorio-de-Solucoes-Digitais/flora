# Checklist — 221 bootstrap FORCE-safe

- [ ] Migration com as 3 funções secdef (REVOKE PUBLIC, guarded ownership/grants, INSERT grants)
- [ ] Handler usa a função de criação (409 preservado); inserts pool-diretos removidos
- [ ] Status usa a função de contagem; startup usa o replace incondicional
- [ ] Probe 14 + mensagem; script autoritativo com os 3 nomes e INSERT grants
- [ ] Ensaio flora_app sem GUC: cria 1x, recusa 2x, conta, substitui hash
- [ ] Leg bootstrap 13/13; oráculo 170; fmt/clippy/test verdes
