# Checklist — 216 concurrent quota proof

- [x] Contrato dispara 4 uploads simultâneos de 6B contra quota 10 (org+workspace)
- [x] Exatamente um 201 e três 413 `file_too_large`; 1 item persistido; 1 blob; 0 `.tmp`
- [x] Cenário executado 3× dentro do contrato (fixtures independentes)
- [x] Piso `files` 9→10 nos dois lugares (`rust.yml`, `FLOORS`); oráculo PASS em 169
- [x] Leg `files` verde no PG descartável (10/10)
- [x] Corrections append-only em OBJETIVO/ROADMAP (quota provada; purge/replay/hub abertos)
- [x] Nenhuma mudança de valores de quota/API fora do teste (salvo fix de corrida, se exposta)
