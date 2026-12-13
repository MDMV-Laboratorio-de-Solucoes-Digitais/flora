# Plan 222 — remover caminhos mortos de delete/restore/purge de arquivos

Base `github/dev` fresca no ato da branch. Assessment: `.specify/assessments/222-purge-consistency/` (`Verdict: go`, Option 2).

1. **Trait** (`flora-core/src/traits/repository.rs`, FileRepository ~446): apagar `soft_delete`, `restore`, `purge_old` (+doc lines); manter `soft_delete_in_tx`.
2. **Impl** (`flora-core/src/repositories/file_repository.rs`): apagar as 3 impls (soft_delete pool ~313, restore ~337, purge_old ~349); conferir imports.
3. **Service** (`flora-core/src/services/file_service.rs`): apagar `delete_file`, `restore_file`, `purge_old_files`; conferir imports órfãos (Duration/Utc se ficarem sem uso).
4. **Prova**: fmt/clippy/test workspace + leg DB de arquivos em PG18 descartável + oráculo; PR com tríade.

Rollback: reverter os commits de remoção (nenhum consumidor de runtime depende deles).
