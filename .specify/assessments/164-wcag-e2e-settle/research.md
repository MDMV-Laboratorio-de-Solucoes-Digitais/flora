# Research - 164

- Diagnóstico por leitura + evidência de CI (dois runs, mesmo head, resultados opostos; endpoints de contraste conformes; `settleAnimations` existe e é usada em 11 call sites — todos menos antes do audit `:480`).
- Alternativa avaliada: `settleAnimations` só antes do audit `:480` (mínimo) vs dentro de `auditAccessibility` (raiz: toda varredura roda em UI estabilizada; call sites que já estabilizam chamam de novo sem custo relevante). Escolhida a segunda, com justificativa no PR.
- Nenhuma fonte externa: mecanismo provado por código do ALVO + runs de CI.
