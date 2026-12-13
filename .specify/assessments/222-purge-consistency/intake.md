# Idea Intake: consistência purge↔DB na superfície de arquivos

- **Slug**: 222-purge-consistency
- **Created**: 2026-12-13
- **Source**: resíduo (5) do checklist SEED no OBJETIVO.md + prompt de orquestração do operador
- **Type**: fix
- **Desvios**: rota curta — 1 eixo sequencial sem spawn (`censo-delete-purge`); decide integral.

## Idea (as captured)

> Resíduos: purge↔DB, replay WS, hub multi-nó. [item 5 da lista do que falta para o SEED, repetido pelo operador neste disparo]

## Restated

O resíduo "purge↔DB" nomeia a consistência entre metadados (PostgreSQL) e bytes (storage local) nos caminhos de deleção/purge de arquivos. A pergunta: onde a inconsistência vive hoje e qual correção cabe — endurecer caminhos, ou remover os que estão mortos e inconsistentes?

## Origin & Context

- **Raised by**: checklist SEED (OBJETIVO.md item 5), investigado neste ciclo
- **Trigger**: único resíduo de código endereçável sem ato do SWE nesta lista

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — purge/restore/delete_file têm algum chamador vivo (rota HTTP, scheduler, teste)?]
- [NEEDS CLARIFICATION: NC-2 — remover fere a leg de contratos de arquivos (hard delete via HTTP usa o caminho _in_tx)?]
