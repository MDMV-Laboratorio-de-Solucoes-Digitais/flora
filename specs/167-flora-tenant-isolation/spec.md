# Feature Specification: Isolamento multi-tenant do Flora (org do IdP, sessão e RLS)

**Feature Branch**: `impl/flora-tenant-rls`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Decisão `zitadel-iam` (Z05/Z08: ADAPT M2, autorização no Flora, RLS `FORCE` + role `NOBYPASSRLS`) e evidência `14-multi-tenancy.md` §8.

## Contexto

O Flora é um RP OIDC que já deriva a organização da sessão de banco verificada
(`jti` reconsultado por request), mas:

- `organizations` não guarda o identificador externo da organização do IdP
  (`idp_org_id`), então não existe mapa IdP ↔ tenant auditável;
- o `organization_id` do token ainda é usado como seletor em pontos onde a
  prova (membership) só é verificada *depois* de abrir a transação;
- as 13 tabelas de tenant têm `ENABLE ROW LEVEL SECURITY` sem policy ativa e a
  aplicação conecta como dono/superuser, então a RLS é inerte (ADR-0005);
- faltam provas automatizadas de que um tenant A não lê o tenant B em nenhum
  caminho (HTTP, lista, busca, WebSocket, fila, cache).

O IdP autentica e agrupa; o Flora autoriza. A organização vinda do token é
**seletor**, nunca prova.

## User Scenarios & Testing

### User Story 1 - Organização do IdP mapeada e única (P1)

Como operadora, quero que cada organização do IdP tenha exatamente uma
organização do Flora, para que um `idp_org_id` nunca aponte para dois tenants.

**Independent Test**: inserir duas organizações com o mesmo `idp_org_id` falha
por unicidade; dois `NULL` continuam permitidos.

**Acceptance Scenarios**:

1. **Given** orgs sem `idp_org_id`, **When** ambas recebem o mesmo valor,
   **Then** a segunda inserção viola UNIQUE.
2. **Given** orgs sem IdP, **When** várias mantêm `NULL`, **Then** não há
   conflito (tenant legado continua válido).
3. **Given** `idp_org_id` gravado, **When** o login resolve a org do IdP,
   **Then** a busca é por igualdade exata e retorna no máximo uma org.

### User Story 2 - Tenant vem da sessão verificada, nunca do token/path/header (P1)

Como usuária, quero que o `organization_id` do JWT seja só um seletor
conferido contra a sessão no banco e contra a membership, para que um token de
A não alcance recursos de B.

**Independent Test**: requisição autenticada de A com path/body/header apontando
para B retorna 401/403/404/422 e nunca um objeto de B.

**Acceptance Scenarios**:

1. **Given** sessão ativa de A, **When** o path `{id}` é de B, **Then** a
   resposta é 404/403 sem abrir transação com o GUC de B.
2. **Given** token de A cujo claim `organization_id` difere da sessão,
   **When** autentica, **Then** 401 (já existente, preservado).
3. **Given** sessão válida de A mas sem membership na org A,
   **When** um handler protegido executa, **Then** 403.
4. **Given** o org do token como seletor, **When** `require_org` retorna,
   **Then** o valor é o da sessão de banco, não o do header
   `X-Organization-ID` (que segue sem valor de autorização).

### User Story 3 - RLS enforceável com role de app sem BYPASSRLS (P1)

Como responsável pela segurança, quero policies RESTRICTIVE com
`FORCE ROW LEVEL SECURITY` e `set_config` transacional, para que a RLS seja
defesa em profundidade real quando a role de aplicação (NOBYPASSRLS) for ligada.

**Independent Test**: conectado como role de app sem `BYPASSRLS`, sem GUC a
consulta retorna zero linhas; com GUC de A só linhas de A aparecem; INSERT com
`organization_id` de B é rejeitado.

**Acceptance Scenarios**:

1. **Given** role de app `NOBYPASSRLS`, **When** `current_setting` está ausente,
   **Then** toda tabela de tenant retorna 0 linhas (fail-closed).
2. **Given** GUC = A em transação, **When** lê por id de B, **Then** 0 linhas.
3. **Given** GUC = A, **When** insere linha de B, **Then** `WITH CHECK` rejeita.
4. **Given** duas transações sucessivas na mesma conexão de pool (A, depois
   B), **When** cada uma consulta, **Then** nenhuma vê dados da outra
   (`set_config(..., true)` não persiste).
5. **Given** as tabelas de tenant, **When** o catálogo é consultado,
   **Then** `relrowsecurity` e `relforcerowsecurity` são verdadeiros e existe
   policy RESTRICTIVE nomeada.
6. **Given** o GUC vazio (`''`), **When** a policy avalia, **Then** o
   `NULLIF(...,'')::uuid` resulta em `NULL` e nega (sem erro de cast).

### User Story 4 - Guards em todas as superfícies (P1)

Como auditora, quero a mesma regra em listas, busca, WebSocket, jobs e cache,
para que nenhuma superfície contorne o handler HTTP.

**Acceptance Scenarios**:

1. **Given** lista de tasks/workspaces/notificações de A, **When** responde,
   **Then** nenhum id de B aparece.
2. **Given** busca textual por um token exclusivo de B, **When** A busca,
   **Then** zero resultados de B; o filtro da busca roda na transação de A.
3. **Given** socket WS de A, **When** o hub publica envelope de B,
   **Then** o evento não é encaminhado.
4. **Given** publish no Valkey, **When** monta o tópico, **Then** o prefixo é
   `org:{organization_id}:` (cache/fila nunca sem tenant).
5. **Given** job assíncrono com payload de tenant, **When** o worker executa,
   **Then** o `organization_id` é obrigatório e revalidado antes da ação
   (não existe fila PGMQ implementada neste workspace; o contrato fica
   registrado para a primeira).

### Edge Cases

- Sessão pré-seleção com organização nil: `require_org` rejeita (400) e o WS
  rejeita (401); nenhuma policy recebe GUC nil para buscar dados de outro
  tenant.
- GUC ausente, vazio, inválido ou de outro tenant: nega; nunca há fallback
  "ver tudo".
- Dono da tabela: `FORCE` faz a policy valer para o dono; superuser/`BYPASSRLS`
  continuam fora (por isso a role de app dedicada).
- Migrações futuras rodando como dono precisam abrir transação com GUC.

## Requirements

### Functional Requirements

- **FR-001**: `organizations` MUST ter `idp_org_id VARCHAR(255) UNIQUE`
  (nulo permitido) e o modelo/repositório MUST expor o campo.
- **FR-002**: O repositório MUST oferecer busca por `idp_org_id` (exata,
  no máximo uma org) e MUST incluir o campo em todos os SELECT/INSERT.
- **FR-003**: `AuthExtractor` MUST manter a sessão de banco como autoridade:
  claim `organization_id`, `sub` e `jti` conferidos contra a linha de sessão.
- **FR-004**: `require_org` MUST devolver a org da sessão verificada e MUST
  rejeitar org nil; nenhum header/path/body MUST alterar esse valor.
- **FR-005**: Handlers que recebem `{id}` de organização MUST comparar o path
  com a org da sessão antes de abrir transação com GUC; divergência MUST ser
  403/404.
- **FR-006**: `POST /auth/select-organization` MUST verificar membership antes
  de abrir a transação de tenant com o GUC da org pedida.
- **FR-007**: A conexão WebSocket MUST verificar membership da sessão na org
  além da sessão; envelope de hub de outra org MUST ser descartado.
- **FR-008**: A migração MUST habilitar `FORCE ROW LEVEL SECURITY` e criar
  policy RESTRICTIVE `flora_tenant_isolation` (com uma permissiva base) em
  todas as tabelas de tenant: `organizations` (`id = GUC`), `users`
  (`EXISTS memberships`), e `memberships, roles, workspaces, channels,
  messages, tasks, files, notifications, sessions, dm_conversations,
  dm_messages` (`organization_id = GUC`).
- **FR-009**: A expressão da policy MUST usar
  `NULLIF(current_setting('app.current_organization_id', true), '')::uuid`
  em `USING` e `WITH CHECK`.
- **FR-010**: O GUC MUST ser definido apenas por `set_config(..., true)` como
  primeira instrução de transação explícita (`flora-core::rls`); `SET` e
  `set_config(..., false)` permanecem proibidos.
- **FR-011**: A role de aplicação documentada MUST ser `NOSUPERUSER
  NOBYPASSRLS` e não pode ser dona das tabelas; um script de bootstrap de
  roles (fora das migrações, ADR-0004) MUST registrar isso.
- **FR-012**: A suíte cross-tenant MUST cobrir: A não lê B em lista, objeto por
  id, busca, WS e cache; sem GUC nega; `WITH CHECK` rejeita escrita cross-org;
  GUC não vaza entre transações no mesmo pool.
- **FR-013**: Os pisos de DB contract (`rust.yml` + `check_gate_integrity.py`)
  MUST ser atualizados para a nova perna, nunca afrouxados.

### Non-goals

- Trocar a connection string de produção para `flora_app` (mudança de
  credencial/rollout: Tier 4, ADR-0006).
- Cutover do Zitadel, passkey, SAML enterprise, instância por tenant.
- Migration de todos os repositórios para `TenantTx` (fase seguinte; esta
  entrega cobre os caminhos de org, busca, WS e os guards centrais).
- WS1 (RP hardening, spec 166: `UNIQUE oidc_subject`, logout federado, rotação
  de refresh, allowlist de `alg`, cookie de `state`, discovery): não presumida
  mesclada; esta spec não depende dela.

## Success Criteria

- **SC-001**: `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings` e `cargo test --workspace` verdes.
- **SC-002**: A perna DB `tenant_isolation` passa com piso igual ao número de
  testes ignorados descobertos.
- **SC-003**: Nenhum teste cross-tenant retorna dado de B para A.
- **SC-004**: `python3 scripts/ci/check_gate_integrity.py` verde no workspace
  local (sem rede).
- **SC-005**: Um banco descartável sem GUC, conectado como role de app,
  retorna zero linhas em tabela de tenant.
