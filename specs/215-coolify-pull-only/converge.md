# Converge 215 — Coolify pull-only guarantee (append-only)

- Spec/plan/tasks/analyze convergidos com o desenho da assessment 215 (Opção 2): o lado-repo entra nesta spec; a reconfiguração das apps no Coolify (item 2 da matriz da decisão) permanece ato do operador após a auditoria da task zero — este PR não a executa nem a simula.
- Cache provado localmente nos dois builders (API: 14m48s → 8,5s com o passo `cargo build` CACHED e binário presente na imagem final, graças ao `cp` para fora do mount na mesma etapa; frontend: 10m43s → 15s com `npm ci` CACHED). Tempos de host local x86_64 — não transferíveis como duração para os runners arm64, apenas como prova de mecanismo (detalhe na evidence).
- Comportamento preservado declarado: tags publicadas, ordem gate-proof→build→webhook, webhooks e `cancel-in-progress: false` byte-idênticos nos workflows; `check_deploy_workflows.py` verde sem afrouxar regra (os parâmetros `cache-from/to` não colidem com nenhum pin).
- Pendente nesta data: CI remoto no head exato e ACR independente (tríade do PR); auditoria viva das apps (NC-3) com o operador.
