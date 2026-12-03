# Checklist - 148: Mensagens diretas na navegação autenticada

## Completude

- [x] O item de navegação tem rótulo, href, ícone e posição definidos (FR-001, US1).
- [x] O estado colapsado tem nome acessível especificado (FR-002, US2).
- [x] Guards e itens existentes estão explicitamente preservados (FR-003).
- [x] Há verificação e2e e de acessibilidade para a rota (FR-004).
- [x] Não-objetivos delimitam realtime, não lidos, edição/exclusão, anexos e backend.

## Clareza

- [x] "Mensagens diretas" é o texto exato, vindo de `nav.directMessages`; nenhuma chave nova é necessária.
- [x] A posição é inequívoca: após Arquivos, antes de Notificações.
- [x] O comportamento expandido vs. colapsado está descrito sem ambiguidade.
- [x] O critério de axe é "sem achados novos" em `/dms`, com WCAG 2.2 AA.

## Consistência

- [x] FR-001..FR-004 não se contradizem e cobrem as duas user stories.
- [x] A spec está alinhada ao concept (sidebar link) e à decision (go, IMPLEMENTACAO).
- [x] Os guards descritos correspondem ao layout e à página existentes, sem novo mecanismo.
- [x] Nenhum requisito implica mudança de API, schema ou contrato.

## Testabilidade

- [x] Link, href, clique, URL e heading são observáveis no e2e.
- [x] O nome acessível colapsado é observável por role/name.
- [x] A não-regressão dos quatro itens é verificável por ordem/hrefs.
- [x] Sucesso e falha de acessibilidade são distinguíveis por axe.

## Escopo

- [x] A mudança cabe em um arquivo de UI e um de teste.
- [x] Não há dependência nova, migration ou alteração de backend.
- [x] Rollback é revert do merge.
- [x] Evidência de execução (screenshot, axe, gates) anexada em `evidence.md`.
