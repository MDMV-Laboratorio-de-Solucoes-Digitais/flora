# Shape — 222 purge↔DB consistency

## Option 1 — Não fazer nada
Appetite: `small` (zero). Os três caminhos seguem como armadilhas prontas; o resíduo permanece aberto. Rejeitada: o censo prova custo de remoção ~zero.

## Option 2 — Remover os três caminhos mortos inconsistentes (recommended)
Apagar service `delete_file`/`restore_file`/`purge_old_files`, trait+impl `soft_delete` (pool), `restore`, `purge_old` de arquivos; manter `soft_delete_in_tx` + `delete_stored_file` (caminho vivo). Appetite: `small`.
- Trade-offs: perde-se a utilidade aparente de purge/restore — que hoje produz órfãos/downloads quebrados; o janitor futuro redesenha do zero com o padrão correto.
- Rabbit holes: chamador oculto — compilador + suíte são a prova final.
- O que derruba: leg de arquivos acusar consumidor oculto (aí volta-se à Option 3 para aquele método).

**Recommended option:** Option 2 — remoção dos caminhos mortos de delete/restore/purge de arquivos.

## Option 3 — Implementar purge correto agora (secdef paths+delete, blobs pós-commit; restore com retenção de blob)
Appetite: `medium`. Machinery completa (migration, probe, grants, retenção de blob muda a semântica do DELETE vivo) sem nenhum chamador/agendador — viola o filtro de consumidor. Rejeitada agora; volta quando o janitor tiver consumidor nomeado.

## Fora do shape (Out of scope da recomendada)
Scheduler/janitor de retenção; rota de restore; purge de tasks/messages; mudanças de schema ou do DELETE vivo.

## Assumptions to Validate
- A1: leg de arquivos verde pós-remoção (DELETE vivo intacto).
- A2: nenhum chamador oculto (compilador como censo final).
