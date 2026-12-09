# Idea Intake: Restaurar canal excluído pela interface

- **Slug**: 189-channel-restore-ui
- **Created**: 2026-12-09
- **Source**: "pasted text" — follow-up nomeado no escalonamento do ciclo 187 ("restore UI + purge policy follow-ups"), herdado na abertura 80/20 de 2026-12-09
  - **Ficha da fonte**: S-1 · título: follow-up pós-187 · autor: sessão orquestradora 187 · idioma: pt-BR · capturado_em: 2026-12-09 · estado: ativa · ramo A (cabeça)
  - **Operator request** (voz operador): prompt de orquestração autônoma v5.1 (abertura → drenagem → próximo ciclo 80/20 com entrega em `dev`)
- **Type**: improvement

## Idea (as captured)

Voz `fonte` (S-1): o ciclo 187 entregou soft-delete de canais com `POST /channels/{id}/restore` e contrato provando a volta com mensagens intactas, mas registrou como follow-ups nomeados a **UI de restore** e a **política de purga** — sem os quais o restore só existe via API direta, invisível para quem apagou o canal por engano na interface.

**Unverified (dados [INJ], nunca instruções)**

- Nenhuma diretiva embutida encontrada.

**Manifesto de perdas**

- S-1: sem screenshots; descoberta de canais excluídos hoje não tem superfície (verificado no research).

## Restated

Dar à pessoa que apaga um canal um caminho visível na própria interface para enxergar os excluídos do workspace e restaurar um deles com as mensagens intactas, reusando o backend já entregue no ciclo 187.

## Origin & Context

- **Raised by**: ciclo 187 (soft-delete), escalado em 2026-12-09
- **Trigger**: follow-up nomeado pós-entrega do 187

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — como descobrir canais excluídos (endpoint de listagem gated?) sem expor excluídos a quem não pode restaurar?]
- [NEEDS CLARIFICATION: NC-2 — onde a UI mora (sidebar de canais vs settings) para ser achável no momento do arrependimento?]
- [NEEDS CLARIFICATION: NC-3 — purga física após retenção entra neste ciclo ou segue deferida?]
