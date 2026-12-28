# Source — eixo `ops-ux`

- **Data**: 2026-12-19
- **Responsável**: subagente general (pesquisa web)
- **Pergunta decisória**: que padrões de UX fazem uma fila operacional (aprovação, atenção, entrega) ser confiável e acionável.
- **Destino das NC**: NC-2 (derivação das filas), NC-3 (visões por papel).

## Recomendações práticas

1. **Três estados explícitos, com "dono da bola"**: `precisa de você agora`
   (risco/bloqueio), `aguardando aprovação` (espera de terceiros) e `pronto para
   entregar`. No GitHub, `success`, `skipped` e `neutral` não bloqueiam, mas
   `failure`, `timeout` e `action-required` exigem revisão [8]. No GitLab, após
   as aprovações exigidas o MR fica pronto, salvo conflito, thread aberta ou
   pipeline vermelha [12].
2. **Ordene por risco → idade → bloqueio, nessa ordem.** Risco: alertas por burn
   rate priorizam o que consome error budget [2]. Idade: aprovações antigas devem
   ser invalidadas quando chega commit novo [9]. Bloqueio: mostre o que ainda
   impede o merge, como o widget do GitLab [12].
3. **"Atenção" só para o acionável.** Toda página deve ser acionável; alertas de
   baixa prioridade frequentes causam fadiga e degradam a atenção aos sérios
   [1]. Alinhe alertas a sintomas que ameaçam SLOs, não a "algo estranho" [1].
4. **Staleness e SLA visíveis por item**: último evento, idade, dono, prazo e o
   que se espera. O on-call do SRE tem SLO de resposta de pager e caminhos de
   escalonamento [3]; o Linear oferece snooze, "unread first" e fila prioritária
   [14].
5. **Checklist de aprovação verificável, não prosa**: CI verde, revisões
   exigidas, code owner/ACR, mídia obrigatória, threads resolvidas, commits
   assinados, deploy ok. São exatamente as travas de branch protection do GitHub
   [9]; o GitLab marca regra impossível como *Action required* e bloqueia o MR
   [12].
6. **Preview, diff e evidência no mesmo lugar**: arquivos alterados, sugestão
   aplicável, anotação do check na linha e link para run/log. O GitHub mostra
   anotações na aba Files e logs com permalink de linha [8][10][11]; o GitLab
   Design hierarquiza widgets de relatório [13].
7. **Auditoria por aprovador**: quem aprovou, em qual SHA, quando, e o que
   invalidou a aprovação. O GitLab mostra status individual e check verde ao lado
   do nome [12]; o GitHub descarta aprovações obsoletas [9]. Timestamp explícito
   no widget: `[NV]`.
8. **Notificação proporcional ao que ela interrompe**: intrusiva só para
   *action-required*, passiva para informação [5]; agrupe alertas em incidentes
   [4].
9. **Tempo real, vazio e visões**: use SSE com `id`/`Last-Event-ID` para
   reconectar sem perder eventos e mostre "atualizado há X" [17]. O vazio deve
   distinguir loading, erro e filtro sem resultado [7]; filtros salvos viram
   visões compartilhadas [15][16]. Visão somente-leitura de observador: `[NV]`.

## Armadilhas/antipadrões

- Fila única misturando espera de terceiros com bloqueio em mim: urgência falsa.
- Tratar check `skipped` como verde sem sinalizar: o GitHub o registra como
  Success e ele não impede merge [8].
- Aprovação antiga continuar válida após novo commit [9].
- Alerta "algo parece estranho", sem sintoma nem ação [1].
- Badge e som para tudo, chamado de "tempo real": ruído [5].
- Estado vazio mudo ("nenhum item"), sem distinguir loading, erro e zero
  resultados [7].
- Item sem timestamp, dono ou link para o PR/run: não auditável.

## Fontes (acesso em 2026-12-19)

- [1] Google SRE Book, *Monitoring Distributed Systems* — https://sre.google/sre-book/monitoring-distributed-systems/
- [2] Google SRE Workbook, *Alerting on SLOs* — https://sre.google/workbook/alerting-on-slos/
- [3] Google SRE Workbook, *On-Call* — https://sre.google/workbook/on-call/
- [4] PagerDuty, *Noise Reduction* — https://docs.pagerduty.com/ai-automation/aiops/noise-reduction
- [5] NN/g, *Indicators, Validations, and Notifications* (17/01/2024) — https://www.nngroup.com/articles/indicators-validations-notifications/
- [7] NN/g, *Designing Empty States in Complex Applications: 3 Guidelines* — https://www.nngroup.com/articles/empty-state-interface-design/
- [8] GitHub Docs, *Status checks* — https://docs.github.com/en/pull-requests/reference/status-checks
- [9] GitHub Docs, *About protected branches* — https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches
- [10] GitHub Docs, *Reviewing proposed changes in a pull request* — https://docs.github.com/en/pull-requests/how-tos/review-pull-requests/reviewing-proposed-changes-in-a-pull-request
- [11] GitHub Docs, *Using workflow run logs* — https://docs.github.com/en/actions/how-tos/monitor-workflows/use-workflow-run-logs
- [12] GitLab Docs, *Merge request approvals* — https://docs.gitlab.com/user/project/merge_requests/approvals/
- [13] GitLab Design, *Merge request reports* — https://design.gitlab.com/patterns/merge-request-reports/
- [14] Linear Docs, *Inbox* — https://linear.app/docs/inbox
- [15] Linear Docs, *Custom Views* — https://linear.app/docs/custom-views
- [16] Atlassian, *Save your search as a filter* — https://support.atlassian.com/jira-software-cloud/docs/save-your-search-as-a-filter/
- [17] web.dev, *Stream updates with server-sent events* — https://web.dev/articles/eventsource-basics
