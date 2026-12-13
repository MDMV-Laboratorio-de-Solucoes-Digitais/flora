# Checklist — 221 bootstrap FORCE-safe

- [x] Migration com as 3 funções secdef (REVOKE PUBLIC, guarded ownership/grants, INSERT grants)
- [x] Handler usa a função de criação (409 preservado); inserts pool-diretos removidos
- [x] Status usa a função de contagem; startup usa o replace incondicional
- [x] Probe 14 + mensagem; script autoritativo com os 3 nomes e INSERT grants
- [x] Ensaio flora_app sem GUC: cria 1x, recusa 2x, conta, substitui hash
- [x] Leg bootstrap 13/13; oráculo 170; fmt/clippy/test verdes
