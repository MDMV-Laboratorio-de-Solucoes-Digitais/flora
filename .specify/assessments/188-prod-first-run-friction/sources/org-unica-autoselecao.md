# Source eixo: org-unica-autoselecao

- **Pergunta**: com exatamente uma organização, a seleção manual pós-login é contrato de segurança ou ausência de auto-seleção — e o que a autoridade tenant depende?
- **Responsável**: subagente explore `ses_da496c473ffeR6UBzvJZQ3SeDp`; verificação do orquestrador em `select-org/+page.svelte` e `flora-api/src/routes/auth.rs:324-405`.
- **Selos**: `[EV]` lido no código/teste/spec em 2026-12-09 (HEAD `2b5eb8d85`); `[INF]` inferência marcada.

## Achados (verificados)

- `[EV]` Login comum (OIDC e password) emite sessão pré-org (`organization_id = Uuid::nil()`) com `next_step: "select_or_create_organization"` sem consultar memberships — `flora-api/src/routes/auth.rs:235-264`, `:455-478`.
- `[EV]` Frontend encaminha incondicionalmente para `/select-org`; nenhum ramo `length === 1` — `callback/+page.svelte:56-61`, `login/+page.svelte:89-94`; guard `(app)` idem — `(app)/+layout.svelte:56-66`.
- `[EV]` `/select-org` carrega `GET /api/v1/organizations` (funciona pré-seleção, sem `require_org()` — `org.rs:102-152`) e só pula a tela se `organizationId` já existir; cada org é um botão com `onclick` manual — `select-org/+page.svelte:39-49,92-102,127-145` (verificado).
- `[EV]` A seleção chama `POST /api/v1/auth/select-organization`, que: rejeita org nil (`422`), revalida sessão ativa do mesmo usuário por `jti`, valida membership em `TenantTx` da org alvo, cria nova sessão org-scoped (`jti` rotacionado), **só então** revoga a anterior e emite JWT — `auth.rs:324-405` (verificado).
- `[EV]` Autoridade por request: `AuthExtractor` revalida sessão DB por `jti` (ativa, não expirada, mesmo `user_id`/`organization_id`) — `extractors/auth.rs:21-97,229-254`; `require_org()` deriva tenant só da sessão/JWT e rejeita nil com 400 — `extractors/auth.rs:168-191`. Header de organização **não** é enviado pelo cliente (`api/client.ts:103-122`, só `Authorization`).
- `[EV]` Refresh preserva org/`jti` (nil permanece nil até selecionar) — `auth.rs:286-322`. Exceção: `POST /bootstrap` já nasce org-scoped e vai direto a `/tasks` — `bootstrap.rs:298-365`.
- `[EV]` Specs 007/008 registraram a seleção explícita como contrato assumido e declararam "no frontend alignment"/"no runtime/API behavior changes" — `specs/007-…/spec.md:9-26`, `specs/008-…/spec.md:9-32`. E2E atual reforça clique manual — `seed-flow.e2e.ts:74-91`.
- `[INF]` Consequência: auto-selecionar no frontend chamando o **mesmo** `POST /auth/select-organization` com o id da única org preserva todas as invariantes acima (membership validada no backend, rotação de `jti`, revogação pós-commit) — nenhuma mudança de backend é necessária para a invariante; o risco residual é de UX/estado (zero orgs, falha da chamada), não de tenant.

## Destino da NC

- NC-2 (`intake.md`): **respondida com fonte** — seleção manual é contrato histórico (007/008), não exigência de segurança do endpoint; a autoridade continua no backend por sessão/membership qualquer que seja o gatilho do clique.

## Lacunas

- `[NV]` Sem execução live de login com usuário de uma org contra DB real nesta fase.
- `[NV]` Comportamento desejado para zero organizações (tela atual já trata `length === 0`) fica para o shape/spec.
