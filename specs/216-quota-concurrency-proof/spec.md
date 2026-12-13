# Spec 216 — concurrent quota proof

Assessment: `.specify/assessments/216-quota-concurrency-proof/` (decision `go`, rota curta declarada).

## Objetivo
Provar sob concorrência real que uploads simultâneos não excedem a quota agregada de bytes (org/workspace), fechando a parte "quota concorrente" do resíduo do checklist do SEED — ou expor e corrigir a corrida, se existir.

## Requisitos
- FR-001: novo contrato DB `db_quota_concurrent_uploads_serialize` em `flora-tests/src/contract/files.rs`: quota org+workspace de 10 bytes, quatro uploads multipart simultâneos de 6 bytes pela rota HTTP real (`files_app`), executados em tarefas concorrentes; exatamente um `201`, três `413 file_too_large`.
- FR-002: o contrato roda o cenário 3 vezes (fixtures independentes por rodada) e afirma a cada rodada: exatamente um item persistido, exatamente um blob armazenado, zero órfãos em `.tmp`.
- FR-003: piso do leg `files` sobe 9→10 em `.github/workflows/rust.yml` (`run_leg`) e em `FLOORS` (`scripts/ci/check_gate_integrity.py`), em lockstep (total 168→169); `check_gate_integrity.py` PASS.
- FR-004: correções de checklist em `OBJETIVO.md`/`ROADMAP.md` (apêndice append-only): quota concorrente marcada como implementada **e provada**; purge↔DB, replay WS e hub multi-nó seguem abertos.
- FR-005: se o contrato falhar, a correção fica no escopo da serialização em `create_with_quota_on` (ordem/escopo dos advisory locks), com o mesmo contrato como regressão — nenhuma mudança de valores de quota ou de API.

## Critérios de aceite
- Leg `files` verde no PG descartável (10/10) em rodada única do leg.
- `cargo fmt --check` e clippy dos crates tocados verdes; oráculo PASS em 169.
- Nenhuma mudança de comportamento fora do teste (salvo fix FR-005, se necessário).

## Não-objetivos
Purge↔DB, replay WS, hub multi-nó, valores de quota, teste de carga/performance.
