# Checklist — 199 UI de importação de tarefas em JSON

- [x] FR-001 Botão nas mesmas condições do CSV (permissão/workspace/importando)
- [x] FR-002 JSON inválido/forma errada ⇒ erro pt-BR sem rede (prova por inspeção do handler + e2e do caminho feliz)
- [x] FR-003 Resumo `1 tarefa(s) importada(s), 1 ignorada(s).` + `L2: title is required` visíveis; título criado no board
- [x] FR-004 Fluxo CSV intacto (suítes verdes; diff não toca o handler CSV)
- [x] FR-005 E2E novo verde localmente e no job advisory do PR
