# Test Roadmap - 150: Editar e excluir DMs do próprio autor

- **Escopo**: FR-001..FR-006.
- **Superfície**: REST `/api/v1/dms/{conversation_id}/messages/{message_id}` + UI `/dms`.
- **Pré-condições**:
  - Rust 1.98.1 e `cargo` disponíveis; `PostgreSQL 18` descartável com `uuidv7()` (migrações aplicadas no boot dos contratos).
  - `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` apontando para a mesma instância de teste.
  - `bun` instalado e dependências de `apps/frontend` instaladas; Chromium do Playwright instalado.
  - Worktree `150-dm-edit-delete` sobre `github/dev`, com T001–T005 implementados.
- **Portas**: em CI, API `3000` e preview `4173`. Se estiverem ocupadas localmente, usar portas isoladas e config Playwright temporária (ignorada pelo git), mantendo o PostgreSQL em container isolado.

## Passos

| # | Ação | Esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0, sem diffs | sim |
| 2 | `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0, sem warnings | sim |
| 3 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` | 11/11 contratos: edição/conteúdo/`updated_at`/validação, exclusão, não-autor `403`, não-participante `403`, fora da conversa `404`; fixtures isoladas | sim |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `PASS`, `dms 11`, `all 12 db contract floors intact (112 total)` | sim |
| 5 | `cd apps/frontend && bun run check` | 0 erros / 0 warnings | sim |
| 6 | `bun run lint` | Prettier + ESLint limpos | sim |
| 7 | `bun run test:unit -- --run --project server` | suíte unitária do server passa | sim |
| 8 | `bun run build` | build de produção conclui | sim |
| 9 | Smoke alvo: `CI=1 PGPORT=<porta> npx playwright test tests/e2e/seed-flow.e2e.ts` | passo 7c envia DM, edita, exibe "editada", exclui e volta ao estado vazio; passo 7 continua determinístico em reexecuções; axe em `/dms` sem achados novos | sim |
| 10 | Captura `17-dm-message-actions.png` (quando `E2E_SCREENSHOT_DIR` estiver definido) | selo "editada" e/ou confirmação de exclusão visíveis | manual/script |
| 11 | `python3 scripts/ci/check_deploy_workflows.py` | workflows de deploy válidos | sim |
| 12 | Confirmar diff: somente os arquivos do plan | nenhuma migration, schema, realtime ou dependência nova | manual |

## Contratos DB (passo 3)

| Contrato | Cobre |
|---|---|
| `db_dm_edit_message_by_author` | `PATCH` do autor (`200`), `trim`, `updated_at > created_at`, leitura pelo par, `422` para vazio/só espaços/10001 e aceite de 10000 |
| `db_dm_edit_forbidden_for_non_author` | Bob participante tenta `PATCH` e `DELETE` na mensagem de Alice: `403` e nenhuma mutação |
| `db_dm_delete_message_by_author` | `DELETE` do autor (`204`), linha ausente na listagem e no `COUNT(*)`, repetição `404` |
| `db_dm_delete_forbidden_for_non_participant` | Carol fora da conversa tenta `DELETE` e `PATCH`: `403`, sem revelar existência, mensagem preservada |
| `db_dm_edit_delete_reject_message_from_other_conversation` | path da conversa Alice/Carol com `message_id` da conversa Alice/Bob: `PATCH`/`DELETE` `404` e mensagem preservada |

## E2E (passo 9)

- O teste localiza o composer por `page.getByLabel(t['dms.placeholder'])`, envia uma mensagem única para Bob e aguarda o `<article>` com o texto.
- Edição: hover no article, botão com `aria-label` `Editar mensagem de Alice Admin`, `textarea` de edição (mesmo label), salvar; verificar o texto novo e o selo `editada`.
- Exclusão: botão `Excluir mensagem de Alice Admin`, confirmação `Confirmar exclusão`, verificar que o texto sumiu e que o estado vazio aparece quando for a única mensagem.
- A limpeza inicial de `dm_messages`/`dm_conversations` da org Acme (`seed-flow.e2e.ts:65-67`) roda antes do primeiro `goto('/dms')`, mantendo o passo 7 determinístico.

## Critérios de falha

- `PATCH`/`DELETE` de não-autor ou não-participante alterando conteúdo/linha → FAIL de FR-003;
- mensagem de outra conversa retornando `200`/`204` em vez de `404` → FAIL de FR-003;
- conteúdo vazio/só espaços ou >10000 persistido → FAIL de FR-004;
- `updated_at` não avançando ou selo "editada" ausente → FAIL de FR-001/FR-005;
- exclusão deixando a linha ou a UI mantendo o texto → FAIL de FR-002/FR-005;
- piso `dms` diferente de 11 ou total diferente de 112 → FAIL de FR-006;
- qualquer migration/schema/realtime/dependência nova → escopo violado;
- e2e instável por DMs residuais → FAIL de determinismo.

## Limpeza e isolamento

- O PostgreSQL é descartável; o teste e2e limpa `dm_messages`/`dm_conversations` da org Acme no início.
- Os contratos usam `Uuid::now_v7()`/emails únicos por teste; nenhum dado de produção é tocado.
- Nenhuma migration é criada ou aplicada além das existentes.

## Rollback

Revert do merge em `dev`; a mudança é de código/rotas e não deixa migration, schema ou dados a migrar. As linhas de DM criadas por testes vivem apenas no banco descartável.
