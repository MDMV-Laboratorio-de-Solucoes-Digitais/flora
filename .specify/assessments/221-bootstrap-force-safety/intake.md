# Idea Intake: bootstrap FORCE-safe (rota, status e overwrite de startup)

- **Slug**: 221-bootstrap-force-safety
- **Created**: 2026-12-13
- **Source**: descoberta da ACR da spec 220 (Advisory-3) + leitura do código nesta sessão
- **Type**: fix
- **Desvios**: rota curta — 1 eixo sequencial sem spawn (`superficie-pre-tenancy`), define/shape compactos, decide integral.

## Idea (as captured)

> Advisory-3 (ACR spec 220): `flora-api/src/routes/bootstrap.rs:324,345` insere a sessão (e todas as tabelas do tenant) num tx de pool puro com `pool.begin()` e sem GUC de tenant — FORCE-unsafe pós-flip para o fluxo inteiro de bootstrap.

## Restated

A superfície pré-tenant de instalação/recuperação — `POST /bootstrap` (cria organização+admin+papel+membership+workspace+sessão), `GET /bootstrap/status` (contagem de organizações) e o overwrite de senha do admin no startup (`FLORA_BOOTSTRAP__ADMIN_*`) — roda em pool direto. Sob o pool `flora_app` com FORCE RLS, cada pedaço falha de um jeito: inserts negados pelo WITH CHECK, contagem zerada, UPDATE de 0 linhas silencioso.

## Origin & Context

- **Raised by**: ACR independente da spec 220; confirmado e ampliado por leitura direta do orquestrador (bootstrap.rs, config/bootstrap.rs:187, policies da migration 20261206)
- **Trigger**: flip RLS operacional pendente (ato do SWE) — sem este conserto, o flip quebra instalação nova e recovery de senha

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — o caminho wildcard expirado (ADR-0007) entra no escopo ou fica fora como morto?]
- [NEEDS CLARIFICATION: NC-2 — ampliar o probe de secdef (11→N) quebra algum piso/teste além da lista no main.rs?]
