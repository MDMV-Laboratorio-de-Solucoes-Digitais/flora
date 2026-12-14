# Evidence — flip RLS em staging e produção (2026-12-14)

## 1) Pré-condição executada pelo SWE no host `[EV]`

Script `scripts/db/bootstrap_tenant_roles.sql` executado via `psql -U postgres -d postgres -v app_password=<vault> -f ...` nos containers `f3824af93560` (staging) e `dff6d792792c` (produção), com saída `DO / ALTER ROLE ×3 / DO / GRANT ×4 / DO / ALTER DEFAULT PRIVILEGES ×4 / DO` — papéis, ownership das funções secdef e grants aplicados. A senha foi gerada pelo agente e depositada em `~/development/MDMV/.tokens/.flora-app-password-20261214` (0600), nunca impressa pelo agente.

## 2) Configuração aplicada via API do Coolify `[EV]`

Para cada uma das duas APIs: (a) `FLORA_DATABASE__MIGRATION_URL` criada com a URL privilegiada anterior; (b) as duas entradas antigas `DATABASE_URL` (user `postgres`) removidas e recriadas com `flora_app` na mesma URL/host, senha lida do cofre. Verificação pós-API (só partes não-secretas): `DATABASE_URL user=flora_app host=<db-reset> pw_len=42`; `MIGRATION_URL user=postgres pw_len=64` — nos dois ambientes.

## 3) Deploy e startup `[EV]`

- Staging: `gh workflow run docker-staging.yml --ref dev` (run 49387825367) SUCCESS; `/health/ready` 200 e `{"status":"ok","search":false,"messaging":false}`.
- Produção: `gh workflow run docker-production-api.yml --ref main` (run 49388493296) SUCCESS; `/health/ready` 200 e health ok.
- Startup com `flora_app` **não** falhou no probe de 14 funções secdef (ADR-0006 passo 2) — prova indireta de que a transferência de ownership feita pelo script é correta.

## 4) Canary autenticado sob FORCE RLS `[EV]`

| Ambiente | login | organizations | select-org | workspaces | tasks | channels | files |
|---|---|---|---|---|---|---|---|
| staging (`qa-staging@…`, org `QA Staging`) | 200 | 200 (1) | 200, rotaciona | 200 | 200 | 200 | 200 |
| produção (`admin@mdmv.qzz.io`, org `MDMV`) | 200 | 200 (1) | 200, rotaciona | 200 | 200 | 200 | 200 |

Tokens org-scoped apenas em memória/tmp; fingerprints diferentes por ambiente; nenhum valor impresso.

## 5) Conclusão

Flip RLS (item 1 do checklist Seed) **fechado nos dois ambientes**, com canary verde — ato realizado no host pelo SWE + envs/deploys/canary pelo agente. B3 (agregador) agora tem a pré-condição Q7 satisfeita; NC-3, IdP, carga `[EV]` seguem com bloqueios próprios (API do Coolify não aceita build_pack de imagem; nenhuma credencial Zitadel/OIDC; sem `docker stats` no host).

Rollback: restaurar `DATABASE_URL` para o usuário `postgres` e remover `FLORA_DATABASE__MIGRATION_URL` nas duas APIs; papéis/grants permanecem no banco (inertes sem o flip).
