# Plan 220 — remover superfície pool-direct morta de sessões

Base `github/dev` fresca no ato da branch (`517286d764`+). Assessment: `.specify/assessments/220-pool-direct-sessions/` (`Verdict: go`, Option 2).

1. **Trait** (`flora-core/src/traits/repository.rs`): apagar as 6 declarações (find_by_id, find_active_by_user_id, update_last_activity, revoke_all_for_user, revoke_for_user_and_organization, clean_expired) com suas doc lines.
2. **Impl** (`flora-core/src/repositories/session_repository.rs`): apagar as 6 impls; conferir imports órfãos resultantes.
3. **Service** (`flora-core/src/services/session_service.rs`): apagar `revoke_all_sessions_for_user` + `update_last_activity`; conferir imports.
4. **Teste** (`flora-tests/src/contract/auth.rs`): trocar `session_repo.find_active_by_user_id(user.id)` + len==1 por contagem SQL direta (`SELECT COUNT(*) ... is_active AND expires_at > NOW()`) no pool do estado de teste, mantendo o `ensure!` e a mensagem.
5. **Prova**: `cargo fmt/clippy/test --workspace` (não-DB) + leg DB auth em PG18 descartável (porta 55432, tmpfs, padrão dos ciclos) + oráculo; PR com tríade.

Rollback: reverter os commits de remoção (métodos mortos sangue-frio; nenhum consumidor depende deles em runtime).
