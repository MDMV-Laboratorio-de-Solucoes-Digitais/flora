# Analyze - 154: realtime de DMs

## Cobertura requisito → tarefa

| Requisito | Tarefas | Evidência |
|---|---|---|
| FR-001 hub tipado | T001 | unit serialização; cargo check |
| FR-002 evento/payload | T001 | unit serialização |
| FR-003 protocolo/assinatura | T002 | unit + e2e participante |
| FR-004 publicação REST | T003 | e2e entrega; sem assinante via REST |
| FR-005 cliente WS | T004 | unit subscribe/dispatch/cleanup |
| FR-006 página | T005 | e2e sem reload; dedupe |
| FR-007 sem migration/dependência | T001–T005 | `git diff --stat`; nenhum Cargo/npm |
| FR-008 dois usuários | T006–T007 | e2e Bob/Alícia |

## Consistência

- O REST continua autoritativo; o evento é emitido depois do commit.
- O alvo de DM é separado do alvo de canal; o `forward_hub_event` não pode entregar um ao outro.
- A assinatura valida participante e organização; o encaminhamento revalida organização.
- Nenhum contrato DB novo; pisos de gate não mudam.
- O frontend não polui `messageStore` de canais com DM.

## Riscos residuais

- Operação multi-instância não é coberta (hub em processo) — non-goal declarado.
- Evento perdido por lag exige recarga — REST é a recuperação; documentado.
- Edição/exclusão em tempo real não é entregue — non-goal; sem regressão do REST existente.

## Veredito

Sem conflito de constituição, tenancy, schema ou gate. Prosseguir para implementação e validação.
