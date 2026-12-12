# Converge 209 — IdP→tenant wiring (append-only)

- Spec/plan/tasks/analyze convergidos: o diff final é o desenho aprovado (claim configurável default-off, flatten no token verificado, resolver com membership obrigatória, resposta condicional), com duas correções de premissa registradas (não são mudanças de comportamento):
  1. Pisos `auth` partiam de **31** em HEAD (reconciliação via `main` no #838), não 28 — lockstep aplicado 31→34, total do oráculo 166.
  2. O `callback` estourou o teto pedantic de linhas (115/100) com o bloco de resolução: extração **verbatim** de `resolve_oidc_user` (mesmas queries/logs/erros), sem supressões.
- Comportamento preservado declarado: com a feature desligada (default) ou qualquer fallback, callback/login responde byte-idêntico ao anterior (sessão nil + `next_step=select_or_create_organization`, sem `organization_id`) — provado pelos contratos pré-existentes verdes na leg `auth` 34/34.
- Pendente nesta data: CI remoto no head exato e ACR independente (tríade do PR). O restante do pacote Seed (tag/release, flip RLS ADR-0006 passo 2, envs de bootstrap em produção, validação de carga, IdP real) segue escalado ao SWE.
