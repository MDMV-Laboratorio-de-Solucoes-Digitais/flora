# Fix — inventário Coolify com diagnóstico NC-3 (2026-12-15)

## Mudança (um arquivo de workflow)

Arquivo: `.github/workflows/coolify-inventory.yml`

1. **Applications** passam a imprimir também `uuid`, `build_pack`,
   `docker_registry_image_tag` e `git_branch` (com header TSV e guarda de
   tipo por célula, padrão já usado na seção de deployments).
2. **Nova seção por app Flora** (uuids lidos da própria listagem — nunca
   hardcoded): deployments recentes via
   `GET /api/v1/applications/{uuid}/deployments?take=20` e **nomes** de
   variáveis de ambiente via `GET /api/v1/applications/{uuid}/envs`
   (jq seleciona só `.key`; valores jamais entram no log). Respostas em
   array puro ou embrulhadas em `.data` são normalizadas; falha de endpoint
   vira `WARN` local à seção.

## Fora de escopo

- Nenhuma alteração em workflows de deploy, webhooks, segredos ou gates.
- Nenhum deploy executado por agente (seção 2 do prompt v5.1): o diagnóstico
  é somente leitura via `workflow_dispatch` do próprio inventário.
- Correção da env `FLORA_API_BASE_URL` no web de staging e eventual rotação
  dos segredos de webhook são atos de painel do SWE/operador — este fix só
  torna ambos verificáveis com `[EV]`.
