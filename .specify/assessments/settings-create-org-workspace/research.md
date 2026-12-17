# Idea Research: Criar Organização/Workspace em Settings não dá retorno

> **Nota de estado (2026-12-16, pós-merge):** C-1, C-4 e C-8 foram resolvidos pelo PR #987 (`dev@d83682a1a`); ver `decision.md`. O registro abaixo permanece como evidência histórica do diagnóstico.

**Evidence confidence (overall): high** (para a decisão tomada: o defeito de contrato/feedback da organização está provado por código e pela fonte do axum na versão do lock; a causa do workspace segue `[NV]` como risco nomeado que não carrega o veredito).

## Pergunta decisória e critério de parada

"Que evidência separa `go` de `kill` para corrigir os dois formulários?" Critério: ou o defeito tem consumidor real e correção de escopo pequeno (`go`), ou é cosmético/inexistente (`kill`). Parada: 2 fontes novas sem mudar disposição (saturação).

## Camada por eixo (rota curta: 4 eixos fundidos em pesquisa sequencial, sem spawn)

| Eixo | Pergunta | Responsável | Achados | NCs | Selos |
|---|---|---|---|---|---|
| E1 code-evidence | O contrato frontend↔backend dos dois formulários está correto? | orquestrador | C-1..C-4, C-6 | NC-1, NC-2, NC-3 | `[EV]` em código com âncora |
| E2 prior-art-canônico | Já existe fluxo correto no próprio produto (e no ecossistema)? | orquestrador | C-6, C-7 | — | `[EV]` |
| E3 restrições | O que o repo já oferece/limita para a correção? | orquestrador | C-8, C-9 | — | `[EV]` |
| E4 alternativas-e-inação | O que muda se não fizermos nada ou só o mínimo? | orquestrador | C-10, C-11 | — | `[INF]` declarado |

## Registro de claims

| id | Afirmação | Selo | Carregante? | Destino |
|---|---|---|---|---|
| C-1 | `OrganizationManager` faz `POST /api/v1/organizations` com `{ name }` apenas | `[EV]` `apps/frontend/src/lib/components/organization/OrganizationManager.svelte:18-21` | sim | research (fato) |
| C-2 | O handler exige `slug: String` (sem default) no corpo | `[EV]` `flora-api/src/routes/org.rs:29-36` (`CreateOrgRequest`) | sim | research (fato) |
| C-3 | Corpo JSON válido que não desserializa no tipo-alvo é rejeitado com **422** antes do handler | `[EV]` axum 0.8.9 (versão do `Cargo.lock`): `src/extract/rejection.rs:9-15` `#[status = UNPROCESSABLE_ENTITY]` para `JsonDataError` | sim | research (fato) |
| C-4 | O `catch` dos dois componentes só registra no console; nada aparece na tela | `[EV]` `OrganizationManager.svelte:26-28`, `WorkspaceCreate.svelte:20-22` | sim | research (fato) |
| C-5 | A falha do workspace vem de sessão sem org, de permissão de papel, ou de validação | `[NV]` — não reproduzido nesta sessão | não (o feedback é o fix proposto) | Gaps: validar no specify com sessão org-scoped |
| C-6 | O fluxo canônico do próprio produto (`select-org`) envia `{name, slug}` e exibe `apiErrorMessage` | `[EV]` `apps/frontend/src/routes/(app)/select-org/+page.svelte:86-101` | sim | research (fato) |
| C-7 | `ApiClient.request` lança `ApiError` com status/mensagem quando `!response.ok` (não retorna silencioso) | `[EV]` `apps/frontend/src/lib/api/client.ts:125-132` | sim | research (fato) |
| C-8 | As chaves de i18n existem para organização (`org.created`, `error.createOrganization`) e `apiErrorMessage` está exportado; workspace não tem chaves de erro/sucesso | `[EV]` `apps/frontend/src/lib/i18n/pt-BR.ts:255-260,451`, `apps/frontend/src/lib/i18n/index.ts:55` | sim | research (fato) |
| C-9 | Não há teste de componente cobrindo `OrganizationManager`/`WorkspaceCreate` | `[EV]` `grep -rln ... --include="*.spec.ts"` sem resultados | sim | research (fato) |
| C-10 | Sem correção, todo clique em "Criar" da organização falha em 100% (422) e ambos os formulários permanecem opacos ao usuário | `[INF]` sobre C-1..C-4 | sim | concept/decide |
| C-11 | No sucesso do workspace, o único sinal é o campo esvaziar (sem mensagem nem refresh de lista) | `[EV]` `WorkspaceCreate.svelte:17-18` | não | concept |

## Users & Demand

- Usuária real em staging (`qa-staging@mdmv.qzz.io`) tentando criar organização/workspace pela tela de configurações e sem retorno algum `[captura]`. Comportamento observado (cliques inefetivos), não desejo declarado.
- Consumidores do defeito: qualquer membro com permissão de criação; o admin que precisa de um workspace novo.

## Prior Art

- No próprio repo, `select-org` é o fluxo canônico: envia `slug`, mostra erro traduzido e navega após sucesso `[EV]` (C-6).
- No ecossistema, o padrão é exibir o erro da operação junto ao formulário (ex.: MDN sobre validação/feedback de formulários <https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Forms/Form_validation>); o `ApiClient` já entrega a mensagem pronta (C-7), então o gap é de apresentação, não de dados.

## Market & Context

- Contexto datado: staging pós-reset, sessão da usuária ativa, backend saudável (`/health/ready` 200 em 2026-12-15/16) `[EV]`. Custo de não fazer: retrabalho de suporte e impressão de produto quebrado em configurações.

## Data & Constraints

- `CreateOrgRequest` exige `slug` `[EV]` (C-2); o rejeitador axum devolve 422 `[EV]` (C-3) com corpo texto "Failed to deserialize the JSON body into the target type".
- `ApiError` carrega status + mensagem (C-7); `apiErrorMessage` traduz com fallback (C-8).
- Sem testes nesses componentes (C-9) → a correção deve nascer com teste.
- Regras do repo: Svelte 5 runes, strings via `t[...]`, PT-BR; lint `no bare allow`.

## Evidence Against the Idea

- Se os botões nem foram clicados (NC-2), o "não fez nada" seria só estado pré-clique; contra-evidência parcial: mesmo pré-clique, o formulário de organização está fadado ao 422 por C-1+C-2+C-3, independentemente do clique.
- A causa exata do workspace é desconhecida (C-5) `[NV]`; um fix só de feedback não a resolve, mas torna qualquer erro visível e acionável — e a criação pode até já funcionar no backend (evidência de sucesso é fraca na UI).

## Gaps & Open Questions

- NC-1 (causa do workspace) → segue `[NV]`; destino: validar no specify com sessão org-scoped e papel consultável (inspect de log de staging ou teste de integração).
- NC-2 (clique efetivo) → segue `[NV]`; não muda a disposição (o defeito da organização é provado sem clique).
- NC-3 (sessão org-scoped/papel) → segue `[NV]`; mesmo destino de NC-1.
- Risco nomeado: se o POST de workspace já funciona, o mínimo ainda entrega feedback de sucesso.

## Sources

- Código do produto (Flora `github/dev`): `OrganizationManager.svelte`, `WorkspaceCreate.svelte`, `select-org/+page.svelte`, `client.ts`, `i18n/{pt-BR,index}.ts`, `flora-api/src/routes/{org,workspace}.rs` (caminhos+linhas nas claims).
- axum 0.8.9 (versão do `Cargo.lock`): fonte local `~/.cargo/registry/…/axum-0.8.9/src/extract/rejection.rs`; doc <https://docs.rs/axum/latest/axum/extract/rejection/enum.JsonRejection.html> (consultada 2026-12-16).
