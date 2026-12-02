# Test Roadmap - 146: DMs 1:1 por organização (fatia REST)

- **Escopo**: FR-001..FR-006. **Superfície**: REST `/api/v1/dms` + UI `/dms`.
- **Pré-condições**:
  - `PostgreSQL 18` descartável em `127.0.0.1:15442` (migrações aplicadas por `sqlx` no boot dos testes).
  - `FLORA_DATABASE__POSTGRES_URL=postgres://flora:flora@127.0.0.1:15442/flora` e `DATABASE_URL` apontando para a mesma instância.
  - Toolchain Rust 1.98.1, `bun` instalado, dependências do frontend instaladas.
  - Worktree `146-dms` sobre `github/dev`, com a migração `dm_conversations`/`dm_messages`, `PgDmRepository`, rotas `/api/v1/dms` e a página `/dms` implementadas.
- **Ambiente de execução**: raiz do worktree.

| # | Ação | Esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0, sem diffs | sim |
| 2 | `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0, sem warnings | sim |
| 3 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` | os 6 contratos passam: criação idempotente, escopo por participante, envio+listagem, self/não-membro rejeitados, não-participante 403, conteúdo >10k rejeitado | sim |
| 4 | `cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1` e novamente `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` | leg `messaging` 11/11 e leg `dms` 6/6 | sim |
| 5 | `python3 scripts/ci/check_gate_integrity.py` | `PASS`, piso `dms 6` e `all 12 db contract floors intact (107 total)` | sim |
| 6 | `bun run check` em `apps/frontend` e `bunx eslint` (rotas, libs e testes tocados) | check `0 ERRORS 0 WARNINGS`; eslint sem achados | sim |
| 7 | `bun run test:unit -- --run --project server` em `apps/frontend` | suíte unitária verde (sem testes unitários novos de `/dms` nesta fatia; a cobertura de `/dms` vem dos contratos DB e do E2E) | sim |
| 8 | `bun run build` em `apps/frontend` | build concluído sem erro | sim |
| 9 | Sonda de navegador real com dois usuários (Alice e Bob, mesma organização): Alice abre `/dms`, cria a conversa com Bob, envia mensagem; Bob autentica, vê a conversa na lista (nome/avatar, preview e horário) e lê a mensagem; em seguida roda `axe` em `/dms` | fluxo completo sem erro; lista e mensagens corretas para os dois lados; `axe` WCAG 2.2 AA sem achados em `/dms` | sim (Playwright) |
| 10 | Rollback: `git revert` do merge em `dev` (sem reescrever histórico) e conferência do retorno ao comportamento anterior de `/dms` | revert limpo; migração revertida conforme política do repo; gate volta ao total anterior | manual |

- **Observações**:
  - A sonda usa API real + Postgres de teste; o passo 9 cobre criação de DM e envio/leitura entre dois usuários, além do `axe`.
  - Sem realtime nesta fatia: não há passo de WebSocket.
- **Rollback**: revert do merge em `dev`.
