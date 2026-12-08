# Plan — 178

1. `flora-api/src/routes/tasks.rs`: em create (após o guard de escrita e o
   BOLA de assignee), se `assignee_id` é Some e != caller, exigir
   TASK_ASSIGN_PERMISSIONS; em update, se o responsável efetivo muda para
   outro usuário não-nulo, exigir a mesma lista antes da escrita (e antes
   da notificação best-effort, que já é pós-escrita na tx).
2. `flora-api/src/routes/org.rs`: `"task:assign"` na lista canônica do papel Member.
3. `dev-seed.sql`: `"TaskAssign"` na lista legada do papel Member.
4. Contratos: novo `db_task_assign_requires_permission` em tasks.rs;
   `task:assign` na fixture Member de notifications.rs; floors tasks 13/total 132.
5. Migração de dados `20261208000001_member_task_assign.sql`: backfill de `task:assign` nos papéis Member builtin já persistidos (a API RBAC não edita builtin).
6. Roteiro + evidência; release documental 0.37.4.
