# Idea Research: Fricção de primeiro uso em produção

- **Slug**: 188-prod-first-run-friction
- **Created**: 2026-12-09
- **Evidence confidence (overall)**: high — fatos decisórios lidos direto no código/spec (HEAD `2b5eb8d85`, verificado pelo orquestrador); runtime de produção permanece `[NV]` e não carrega disposição.

## Camada ASSESS (pergunta + eixos + destino das NC)

Pergunta decisória: por item, o comportamento observado é contrato deliberado ou lacuna — e a correção cabe em appetite pequeno sem enfraquecer autoridade tenant/`409` anti-takeover?

| Eixo | Pergunta | Fonte (`sources/`) | NC |
|---|---|---|---|
| tema-padrao-sistema | default sem preferência salva? `prefers-color-scheme` honrado? | `sources/tema-padrao-sistema.md` | NC-1 respondida |
| org-unica-autoselecao | seleção manual é contrato de segurança? | `sources/org-unica-autoselecao.md` | NC-2 respondida |
| membro-removido-recriar-senha | conta persiste? reuso/reset/delete existem? | `sources/membro-removido-recriar-senha.md` | NC-3 respondida (fato); intenção `[NV]` |
| erro-posicao-formulario | onde o erro renderiza? foco/associação? | `sources/erro-posicao-formulario.md` | — (transversal ao item 3) |
| prior-art-interna | decisões anteriores e vigência (121/007/135/098)? | `sources/prior-art-interna.md` | — |
| adversarial-seguranca | invariante tenant + senha da screenshot aplicada? | `sources/adversarial-seguranca.md` | reforça NC-2/NC-3 |

Registro de claims (id · afirmação · selo · destino): C-1 tema claro sem `matchMedia` `[EV]` → item 1; C-2 exclusão deliberada do `system` em 121 `[EV]` → supersessão explícita no item 1; C-3 seleção manual sem ramo org-única `[EV]` → item 2; C-4 `POST /select-organization` preserva invariantes `[EV]` → item 2 viável só-frontend; C-5 revoke apaga só membership, conta persiste `[EV]+[INF]` → item 3; C-6 reuso sem senha existe `[EV]` → item 3; C-7 reset por admin inexistente (só env de startup) `[EV]` → item 4; C-8 erro no topo sem foco/`describedby` `[EV]` → item 3; C-9 `409` não aplicou a senha da screenshot `[EV]` → risco residual nomeado; C-10 reveal-on-generate é desenho 135/137 `[EV]` → não tratar como defeito.

## Users & Demand

- Usuário real em produção observou os três atritos numa única sessão (tema ≠ SO, clique obrigatório com uma org, beco sem saída ao recriar membro removido com erro fora do viewport) — [source: intake.md S-1/S-2] (confidence: high para existência; é n=1 operador)
- Comportamento observado, não desejo declarado: o operador tentou ativamente gerar/anotar senha nova e esbarrou no `409` — [source: intake.md, sources/membro-removido-recriar-senha.md] (confidence: high)
- Tema e seleção de org afetam todo primeiro login; o beco de membro afeta quem administra usuários locais — [INF] (confidence: medium)

## Prior Art

- Tema: 121 entregou só claro/escuro e excluiu `system` do escopo explicitamente — [source: `121-settings-theme-selector/decision.md:32`, verificado] (confidence: high)
- Org: 007 decidiu seleção explícita server-side; 009 entregou a UI depois, sem auto-seleção — [source: `sources/prior-art-interna.md`] (confidence: high)
- Membros/senha: 122 (só existente) → 135/137 (provisionamento com senha, `409` anti-takeover, gerador com reveal); `must_change_password` deferida — [source: `sources/prior-art-interna.md`] (confidence: high)
- Recovery: 098/100/107 — só bootstrap admin via env na inicialização; sem fluxo de produto — [source: `sources/prior-art-interna.md`] (confidence: high)

## Market & Context

- Alternativa atual do usuário: aceitar o tema claro até achar o seletor em `/settings`, clicar na única org, e — no beco de membro — desmarcar o checkbox manualmente lendo um erro fora da tela, ou recorrer ao recovery por env (reinício com variável) fora da UI — [source: sources/*] (confidence: high quanto ao código; custo de inação baixo por sessão, repetido a cada primeiro uso)
- Nenhuma fonte externa buscada: padrão `prefers-color-scheme`/auto-seleção é convenção de plataforma, mas nenhuma afirmação carregável depende de fonte externa (regra de fetch do §2; hosts não allowlistados ⇒ `[NV]` externo, não-carregante).

## Data & Constraints

- Autoridade tenant = sessão DB/`jti` + membership validada em `TenantTx`; org jamais de header — [source: `sources/adversarial-seguranca.md`] (confidence: high)
- Pisos/contratos existentes protegem o `409` anti-takeover; alterá-lo exige ciclo próprio — [source: `sources/membro-removido-recriar-senha.md`] (confidence: high)
- Frontend: floor "widely available" (WCAG 2.2 AA via axe no gate); `matchMedia`/`prefers-color-scheme` são widely available — [source: `apps/frontend/AGENTS.md:5-7`] (confidence: high)
- `[NV]` Volumes de produção (logins/dia, contas locais sem senha anotada) desconhecidos — não carregam disposição.

## Evidence Against the Idea

- Tema `system` e org automática contrariam decisões registradas (121 excluiu; 007 assumiu seleção explícita): sem supersessão explícita, viram regressão de contrato — [source: `sources/prior-art-interna.md`] (confidence: high)
- Reset de senha por admin enfraquece a fronteira anti-takeover se mal desenhado (quem reseta quem, enumeração, sessões vivas) — [source: `sources/adversarial-seguranca.md`] (confidence: high)
- Reveal-on-generate expõe a senha em screenshot por desenho (135/137): "corrigir" removendo o reveal quebraria a entrega admin→usuário — [source: `sources/adversarial-seguranca.md`] (confidence: high)
- Ganho por item é pequeno e cosmético isolado; o valor está no conjunto de primeiro uso — [INF] (confidence: medium)

## Gaps & Open Questions

- `[NV]` Runtime Chromium/prod: FOUC de tema, distância erro→botão em viewport real, anúncio SR — validação fica para o specify/E2E.
- `[NV]` Intenção de produto para conta removida (reuso basta vs reset necessário) — resolvida no shape como opção deferida, não como fato.
- `[NV]` Senha da screenshot: se reutilizada fora do Flora, tratar como exposta (recomendação ao operador, fora do código).

## Disposições provisórias por item (formato do decide)

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1 tema-padrão = sistema | ADAPT | A | A | M | A | Lacuna deliberada de 121, correção só-frontend com preferência salva vencendo |
| 2 auto-seleção org única | ADAPT | A | A | A | A | Mesmo endpoint valida membership/`jti`; zero mudança backend |
| 3 erro junto ao form + reuso em 1 ação | ADAPT | A | A | A | M | Fluxo já existe; falta proximidade/foco e atalho para o caminho sem senha |
| 4 reset de senha por admin da org | DEFER | M | B | M | B | Superfície de auth nova; exige threat model próprio, fora do appetite pequeno |

## Sources

- `sources/tema-padrao-sistema.md`, `sources/org-unica-autoselecao.md`, `sources/membro-removido-recriar-senha.md`, `sources/erro-posicao-formulario.md`, `sources/prior-art-interna.md`, `sources/adversarial-seguranca.md` (código/spec do repo, HEAD `2b5eb8d85`; nenhum fetch externo — policy: sem URL na fonte)
