# Research — 222 purge↔DB consistency

**Evidence confidence (overall): high**

Pergunta decisória: a inconsistência vive no caminho vivo de DELETE ou só em código morto? Critério de parada: censo de chamadores + leitura dos 3 caminhos `[EV-local]`.

## Camada por eixo (rota curta)
- Eixo único `censo-delete-purge` — orquestrador sequencial.

## Achados (leitura 2026-12-13)
1. **Caminho vivo correto**: rota DELETE (files.rs:502) usa `soft_delete_file_in_tx` (TenantTx) e só depois do commit chama `delete_stored_file` (blob após commit, warn em falha) — padrão documentado desde a spec 134. DB é a autoridade; blob é best-effort pós-commit.
2. **`purge_old_files` (morto)**: `purge_old` apaga linhas permanentemente sem tocar nos blobs — `storage_path` morre com a linha; bytes órfãos vazam para sempre. Zero chamadores (sem rota, sem scheduler, sem teste).
3. **`delete_file` (morto)**: apaga o blob **antes** do UPDATE de soft-delete e engole o erro (`let _ =`) — se o UPDATE falhar, a linha viva aponta para blob inexistente (inconsistência inversa). Zero chamadores na API.
4. **`restore_file` (morto)**: restauraria o metadado, mas o blob já foi removido no soft-delete vivo — download quebraria. Zero chamadores, sem rota.
5. `purge_old` do repositório é DELETE pool-direto cross-tenant — sob FORCE sem GUC afetaria 0 linhas (mesma classe da 220).

NC-1 respondida: nenhum chamador vivo dos três (grep workspace `[EV-local]`). NC-2 respondida: a leg de arquivos exercita o DELETE vivo via HTTP (`_in_tx`), não os mortos; remoção não altera contagem de testes.

## Users & Demand
Consumidor real da correção: o futuro janitor de retenção (inexistente hoje) e quem vier a chamar essas APIs. A correção impede que a primeira implementação futura herde caminhos inconsistentes prontos-para-uso.

## Prior Art
Spec 220 removeu a superfície morta analógica em sessões (mesmo censo, mesma doutrina: sem consumidor → remover; re-adicionar endurecido quando houver). Spec 134 já fixou o padrão correto de delete (blob pós-commit) que o caminho vivo segue.

## Market & Context
N/A externo.

## Data & Constraints
- 1 impl de `FileRepository`; sem fakes.
- Remoção não exige migration (o schema suporta purge futuro via nova função/método).
- Tasks têm purge próprio vivo (`purge_old_in_tx`, task_service:368) — fora de escopo; arquivos não têm equivalente, e criá-lo sem scheduler viola o filtro de consumidor.

## Evidence Against the Idea
Contra remover: apaga a "utilidade pronta" de purge/restore. A favor: hoje são três armadilhas (órfãos, ordem invertida, restore sem blob) com zero consumidores; o janitor futuro precisa do desenho FORCE-safe com captura de paths de qualquer forma — nada se perde além de código quebrado.

## Gaps & Open Questions
- A1: a leg de arquivos (incl. delete via HTTP) permanece verde pós-remoção — executar.
- Janitor futuro: registrar como trabalho novo com consumidor (scheduler/rota), desenho secdef/TenantTx + paths capturados antes do DELETE.

## Sources
- `flora-core/src/services/file_service.rs:571-651`, `repositories/file_repository.rs:313-356`, `traits/repository.rs:446-455`, `flora-api/src/routes/files.rs:502-547` (leitura 2026-12-13); grep de chamadores workspace.
