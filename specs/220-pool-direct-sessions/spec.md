# Spec 220 — remover superfície pool-direct morta de sessões

Assessment: `.specify/assessments/220-pool-direct-sessions/` (decision `Verdict: go`, rota curta; censo completo de chamadores em research.md).

## Objetivo
Eliminar do `SessionRepository`/`SessionService` as operações pool-direct sem consumidor vivo que falhariam silenciosamente sob FORCE RLS pós-flip `flora_app`, preservando byte-a-byte o comportamento dos caminhos vivos endurecidos na spec 214.

## Requisitos
- FR-001: remover do trait `SessionRepository` (flora-core/src/traits/repository.rs): `find_by_id`, `find_active_by_user_id`, `update_last_activity`, `revoke_all_for_user`, `revoke_for_user_and_organization`, `clean_expired`.
- FR-002: remover as 6 impls correspondentes em `PgSessionRepository` (flora-core/src/repositories/session_repository.rs), mantendo intactos: `find_by_jti` (secdef), `create`/`create_in_tx` (TenantTx), `revoke`/`revoke_by_jti`/`revoke_all_for_user_except_jti` (secdef) e o método inerente `revoke_for_user_and_organization_in_tx`.
- FR-003: remover do `SessionService` (flora-core/src/services/session_service.rs) os wrappers mortos `revoke_all_sessions_for_user` e `update_last_activity`.
- FR-004: no contrato DB de auth (flora-tests/src/contract/auth.rs, teste de rotação de password), substituir a asserção via `find_active_by_user_id` por query direta de contagem sobre `sessions` (pool bypass do ambiente de teste), provando o mesmo fato: exatamente 1 sessão ativa do usuário após a rotação. Nenhum teste removido; contagem de pisos inalterada.
- FR-005: nenhum outro arquivo muda de comportamento: sem migration, sem mudança de probe (11 funções), sem tocar handlers, pisos (170) ou workflows.

## Critérios de aceite
- Grep workspace pelos 8 nomes removidos em `*.rs`: zero ocorrências fora de docs históricos (.specify/specs/docs antigos — não reescrever história).
- `cargo test --workspace` (não-DB) + `cargo clippy --workspace --all-targets -D warnings` + `cargo fmt --check` verdes.
- Leg DB do contrato de auth verde em PostgreSQL 18 descartável (mesmo padrão dos ciclos anteriores), incluindo o teste de rotação reescrito.
- Oráculo `check_gate_integrity.py` PASS (170).

## Não-objetivos
Endurecer via secdef os métodos removidos; janitor de expiradas; touch de atividade; qualquer mudança em outros repositórios/tabelas; tocar a promoção #903 (ato do SWE).

## Preservado (declarado)
Logout (`revoke_session`), change-password (`except_jti`+CAS), revoke de membro RBAC (`_in_tx`), create/find_by_jti de sessão — comportamento e assinaturas intocados.
