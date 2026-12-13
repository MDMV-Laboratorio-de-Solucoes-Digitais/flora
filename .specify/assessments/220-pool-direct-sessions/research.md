# Research — 220 pool-direct sessions

**Evidence confidence (overall): high**

Pergunta decisória: remoção (Option A) vs endurecimento FORCE-safe (Option B)? Critério de parada: censo completo de chamadores `[EV-local]` — satura por construção (grep no workspace inteiro).

## Camada por eixo (rota curta declarada no intake)

- Eixo único `censo-de-chamadores` — pergunta: quem chama cada método pool-direct de `SessionRepository`/`SessionService`? Responsável: orquestrador (sequencial). Selos: `[EV-local]` grep/leitura nesta sessão.

## Censo (session_repo.* em flora-tests+flora-core+flora-api, 2026-12-13)

| Método | Impl | Chamadores vivos | Destino NC |
|---|---|---|---|
| `find_by_id` | pool `WHERE id` | **0** | NC-1 respondida |
| `find_active_by_user_id` | pool `WHERE user_id` | 1 (teste contrato auth.rs:2326) | NC-1 respondida |
| `update_last_activity` | pool UPDATE | 0 (só wrapper service morto) | NC-1 respondida |
| `revoke_all_for_user` | pool UPDATE | 0 (só wrapper service morto) | NC-1 respondida |
| `revoke_for_user_and_organization` (pool) | pool UPDATE | 0 (uso vivo é o `_in_tx` em rbac.rs:789) | NC-1 respondida |
| `clean_expired` | pool DELETE | 0 | NC-1 respondida |
| service `revoke_all_sessions_for_user` / `update_last_activity` | wrappers | **0** em api/core | NC-1 respondida |
| `create` / `find_by_jti` / `revoke` / `revoke_by_jti` / `*_except_jti` / `*_in_tx` | TenantTx/secdef (spec 214) | vivos (logout auth.rs:481, change-password :439, rbac _in_tx) | fora de escopo — preservados |

NC-2 respondida: remover métodos não altera contagem de testes (o único teste afetado, o contrato de rotação em auth.rs, permanece e só troca a asserção de lista por query direta — piso inalterado, a re-derivar no oráculo).

## Users & Demand

Consumidor real é negativo: nenhum handler/service/teste vivo consome os 6 métodos (exceto a asserção única teste-only). O "consumidor" da remoção é o flip `flora_app` futuro: superfície morta pool-direct é a categoria exata de defeito que o ensaio da spec 214 achou em produção (revoke/update via pool falhando sob FORCE).

## Prior Art

Spec 214 migrou os métodos **vivos** para secdef/TenantTx e deixou estes dois nomeados como resíduo sem chamadores. Spec 193 criou `except_jti` como a forma endurecida de revogação-em-lote. Padrão do repo: método sem consumidor não ganha machinery nova (filtro de consumidor do prompt v5 Anexo F).

## Market & Context

N/A externo — decisão inteiramente local (censo no código). Nenhuma fonte externa carregada.

## Data & Constraints

- Trait tem exatamente **1 impl** (`PgSessionRepository`) `[EV-local]` — sem fakes para quebrar.
- Remoção não exige migration, não altera as 11 funções secdef nem o probe de startup, e não toca pisos (170).
- Sob FORCE RLS sem GUC, os métodos removidos retornariam vazio/0 linhas silenciosamente (reads) ou erro espúrio "session not found" (update) — o defeito latente que a remoção elimina.

## Evidence Against the Idea

Contra remover: `clean_expired`/`update_last_activity` parecem utilidades futuras óbvias (janitor de sessões, touch de atividade no extractor) — removê-los adia essas features. A favor: hoje são armadilhas FORCE-unsafe com cara de API pronta; quando (se) forem desejados, o desenho correto já é conhecido (secdef/TenantTx, padrão 214) e re-adicioná-los endurecidos custa menos que manter a ilusão de que funcionam. Endurecer agora (Option B) pagaria migration+probe+bootstrap por código sem consumidor.

## Gaps & Open Questions

- A1: a asserção reescrita do contrato auth (query direta) mantém a prova de "exatamente 1 sessão ativa pós-rotação" — validar na leg DB local.
- NC-1/NC-2: respondidas com fonte `[EV-local]` (tabela acima).

## Sources

- `flora-core/src/repositories/session_repository.rs`, `traits/repository.rs`, `services/session_service.rs` (leitura 2026-12-13).
- Grep workspace: `session_repo.*` (censo), `find_active_by_user_id`, `revoke_for_user_and_organization`, `clean_expired`.
- `flora-tests/src/contract/auth.rs:2326`, `flora-api/src/routes/{auth.rs:439,481,rbac.rs:789}`.
