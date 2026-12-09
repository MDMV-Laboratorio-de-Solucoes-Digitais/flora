# Source eixo: membro-removido-recriar-senha

- **Pergunta**: ao remover um membro em `/settings`, o que acontece com a conta local/senha, e existe fluxo admin de (a) re-adicionar reusando a conta, (b) resetar senha de conta existente, ou (c) apagar a conta?
- **Responsável**: subagente explore `ses_da496c471ffeMENvKBig48Z245`; verificação do orquestrador em `rbac.rs:594-712` e `:747-792`.
- **Selos**: `[EV]` lido no código em 2026-12-09 (HEAD `2b5eb8d85`); `[INF]` inferência marcada; `[NV]` não observado ao vivo.

## Achados (verificados)

- `[EV]` Remover = **revoke**, não deleção de conta: frontend chama `POST /roles/{roleId}/revoke`; backend deleta só a linha de membership (`delete_with_role_in_tx`, `rbac.rs:770-772` — verificado) e revoga sessões `(user, org)` na mesma tx (`:785-787` — verificado). Nenhuma escrita em `users`/`password_hash` nesse caminho.
- `[INF]` Conta local e credencial sobrevivem à remoção → o e-mail continua "já cadastrado" para nova criação com senha. É exatamente o erro da captura S-2.
- `[EV]` (a) Re-adicionar **sem** senha existe: sem `password`, `add_member_in_tx` busca usuário ativo por e-mail e cria só a membership (`rbac.rs:653-683` — verificado); o frontend omite `password`/`display_name` quando o checkbox está desmarcado (`MemberManager.svelte:159-164`).
- `[EV]` (a) **Com** senha, e-mail existente é rejeitado **antes** de qualquer escrita: `provision_new_member_user_in_tx` retorna `DuplicateEntry` (409) ao achar o usuário (`rbac.rs:605-609` — verificado); contrato anti-takeover mantém o usuário pré-existente intacto (`flora-tests/src/contract/rbac.rs:750-764`).
- `[EV]` (b) Reset/troca de senha por admin via HTTP/UI: **não existe**. Grep do orquestrador por `reset|set_password|change_password|forgot` em `flora-api/src/routes/` = 0 matches; routers de auth/rbac não expõem a operação. Único overwrite de hash existente: recovery de startup por env (`bootstrap.rs:101-167`, specs 098/100/107) — não é fluxo de `/settings`.
- `[EV]` (c) Deleção/desativação de conta por admin: não exposta — `UserRepository` não tem `delete`; `deactivate` só aparece em contratos de teste, sem handler.
- `[EV]` Helper `set_password_hash_if_absent` só preenche hash `NULL` e não tem chamador em `flora-api` — não serve para conta que já tem senha.
- `[NV]` Estado da conta específica do relato (ativa? hash presente?) e sessões fora da org removida não verificados ao vivo.

## Destino da NC

- NC-3 (`intake.md`): **respondida com fonte** quanto ao fato (conta persiste; reuso sem senha existe; reset admin não existe). A **intenção de produto** (reusar vs resetar) segue `[NV]`/pergunta de shape — não é fato de código.

## Lacunas

- `[NV]` Execução live/DB; reação do login por senha da conta removida fora da org (sessão nil pós-login continua emitida, rotas tenant exigem membership) é `[INF]` do caminho de código.
