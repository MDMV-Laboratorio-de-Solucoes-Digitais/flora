# Spec 222 — remover caminhos mortos inconsistentes de delete/restore/purge de arquivos

Assessment: `.specify/assessments/222-purge-consistency/` (decision `Verdict: go`, Option 2; censo de chamadores em research.md).

## Objetivo
Eliminar a inconsistência DB↔storage do resíduo "purge↔DB" removendo as três operações públicas de arquivos sem chamadores e inconsistentes, preservando intacto o DELETE vivo (spec 134: soft-delete em TenantTx → blob removido pós-commit).

## Requisitos
- FR-001: remover do trait `FileRepository`: `soft_delete` (pool), `restore`, `purge_old` — mantendo `soft_delete_in_tx`.
- FR-002: remover as impls correspondentes em `PgFileRepository`.
- FR-003: remover do `FileService`: `delete_file` (blob antes do UPDATE, erro engolido), `restore_file` (metadado sem blob), `purge_old_files` (linhas sem tocar bytes). Manter `soft_delete_file_in_tx` e `delete_stored_file` byte-intocados.
- FR-004: nenhum outro comportamento muda: DELETE HTTP, quotas, download/restore de outros domínios, migrations, pisos (170) e workflows intocados. Nenhum teste removido (a leg de arquivos não consumia os mortos).

## Critérios de aceite
- Grep em `*.rs` (core/api/tests) pelos nomes removidos no domínio de arquivos: zero (homônimos de tasks/messages/canais são traits distintos e permanecem).
- `cargo fmt/clippy -D warnings/test --workspace` verdes.
- Leg DB de arquivos verde em PG18 descartável (DELETE vivo exercitado via HTTP).
- Oráculo PASS (170).

## Não-objetivos
Janitor de retenção/scheduler; rota de restore; purge FORCE-safe novo; tocar tasks/messages; schema/migrations.

## Preservado (declarado)
DELETE soft + blob pós-commit (files.rs), restore de canais, purge de tarefas (`_in_tx` vivo), quotas e downloads.
