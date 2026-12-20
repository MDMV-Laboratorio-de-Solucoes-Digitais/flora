# Concept (shape): Visibilidade operacional da fábrica no Flora

- **Slug**: `flora-factory-jobs-monitor`
- **Created**: 2026-12-19
- **Recommended option:** **B** (tela read-only mínima com fonte server-side read-only)

## Options considered

### A. Do nothing / manter morning report + CLI + health server

Comportamento observável: o operador continua lendo o relatório matinal, a CLI e
os PRs no Forgejo; nada muda no Flora. Appetite: small. Trade-offs: custo zero e
nenhum acoplamento novo, mas mantém a troca de contexto e não codifica o
checklist de aprovação. O que a derruba: se a triagem manual já for suficiente
para 1 usuário, é a resposta honesta.

### B. Tela read-only no Flora, alimentada por endpoint read-only da fábrica (recomendada)

Comportamento observável: o operador autorizado entra no Flora, abre "Fábrica" e
vê quatro filas (em andamento, aguardando aprovação, atenção do SWE, prontos para
entrega), cada item com estado derivado, idade, dono, link para PR/run/validação e
checklist do "ESTADO FINAL ACEITÁVEL". Troca entre tabela (padrão) e quadro
(Kanban com WIP); prévia de mídia em popover acessível. Nenhuma ação de escrita:
aprovar continua sendo no Forgejo/processo atual. Appetite: medium.

- Depende de: endpoint read-only no hub da fábrica (estender o health server ou
  API própria) + proxy/backend do Flora com autorização; nunca browser→SQLite.
- Trade-offs: entrega valor real sem criar um segundo cérebro; exige trabalho
  cross-repo e um modelo de autorização.
- Rabbit holes: derivação das filas, tempo real, multiusuário, preview de mídia.
- O que a derruba: NC-3 exigir multiusuário amplo, ou o custo do caminho de dados
  superar o valor para 1 operador.

### C. Plataforma completa (bridge mediando eventos, tempo real, múltiplas visões e ações)

Comportamento observável: filas ao vivo, DAG/timeline/matriz, aprovar e pedir mudança
pela tela, multiusuário por organização. Appetite: large. Trade-offs: melhor UX
final, porém acopla os três projetos, multiplica superfície de segurança e
antecede demanda provada. O que a derruba: complexidade sem consumidor validado.

### D. Reaproveitar o dashboard existente da fábrica (iframe/embed ou link)

Comportamento observável: o operador abre o `/dashboard` do
`factory_health_server.py` a partir do Flora. Appetite: small. Trade-offs:
quase sem custo e já existe; mas não integra a identidade/permissões do Flora nem
o checklist, e o dashboard atual é operacional, não uma fila de decisão. O que a
derruba: se o embed for suficiente e seguro para o operador.

## Recommended option: B

A menor coisa que resolve o problema central (decidir com confiança o que fazer
em seguida) sem inventar um servidor de estado novo nem duplicar a fábrica. A
tela é read-only; a autoridade continua onde já está (Forgejo/fila/humano).

- **Appetite**: medium (uma fatia de UI no Flora + um endpoint read-only + testes).
- **Trade-offs**: não terá todas as visões nem tempo real no v1; a derivação será
  explícita e conservadora (desconhecido nunca vira "pronto").
- **Rabbit holes**: procurar uma fonte única que não existe; tentar ler SQLite do
  browser; hover/tooltip para mídia; multiusuário sem decisão.
- **O que a derruba**: exposição de dados sem autorização server-side; nenhum
  caminho de dados aceitável dentro do contrato; derivação não testável.

## Fora do shape (da recomendada)

- Ações de escrita (aprovar, mesclar, pedir mudança) pela tela.
- DAG, timeline e matriz no v1 (DEFER até pergunta real).
- Tempo real por WebSocket; SSE só se a atualização justificar.
- Multiusuário amplo; começa restrita ao operador autorizado, salvo decisão de NC-3.
- Qualquer mudança no `autonoma-plugin`, no Flora além da tela e na fábrica além
  do endpoint read-only.

## Assumptions to Validate

1. Existe um caminho de dados server-side aceitável dentro do contrato
   (endpoint no hub + proxy no Flora), sem import cruzado.
2. O operador aceita acesso restrito (SWE) no primeiro momento, ou decide
   multiusuário com regras claras.
3. As quatro filas podem ser derivadas deterministicamente e testadas com
   fixtures, com desconhecido/stale rotulado.
4. O volume real cabe em tabela/quadro sem virtualização sofisticada.
5. O checklist do "ESTADO FINAL ACEITÁVEL" é codificável a partir dos artefatos
   existentes (validação, release, mídia, PR/CI).
