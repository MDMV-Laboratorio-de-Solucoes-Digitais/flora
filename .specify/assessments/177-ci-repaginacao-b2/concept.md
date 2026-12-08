# Concept: repaginação de CI/CD — Fase B2 (CI-177a)

- **Slug**: 177-ci-repaginacao-b2
- **Created**: 2026-12-08
- **Recommended option**: C — `CI-177a`: `shared` versionado + `unknown ⇒ full` + nightly, com jobs advisory condicionais e required intactos

## Options

### Option A — Somente rede noturna (smallest thing that could work)

- **Sketch**: não mexer na seleção por PR; acrescentar apenas uma execução completa agendada por noite. O usuário continua pagando os jobs advisory em cada PR, mas ganha uma rede periódica para falhas fora do diff. "Não fazer nada" é o extremo dessa opção: manter a baseline e o `CI-01a` aberto.
- **Appetite**: small (dias).
- **Trade-offs**: quase nenhum risco de regularidade e nenhuma mudança no comportamento de PR; não reduz runner-min/PR e não corrige o skip silencioso de mudanças de configuração.
- **Rabbit holes**: custo noturno adicional sem medição de benefício; duplicação de execuções se ambos os workflows agendarem o mesmo horário.

### Option B — Seleção fina por teste como gate (large)

- **Sketch**: mapear arquivos alterados diretamente ao subconjunto de testes a executar e transformar isso em gate. O usuário pagaria só o necessário, com ganho potencial maior que a Opção C.
- **Appetite**: large (meses, na prática do repo).
- **Trade-offs**: máxima redução potencial de runner-min; exige replay shadow com escape≈0 incluindo fault-injection antes de virar gate, e mexeria na superfície de gates/pisos — o que a governança local e a instrução não autorizam nesta fatia.
- **Rabbit holes**: calibragem do mapa arquivo→teste; risco de escape (teste relevante não rodar) e de enfraquecimento de gate; a instrução condiciona explicitamente a adoção ao replay shadow [EV: INBOX].

### Option C — `CI-177a`: `shared` versionado + `unknown ⇒ full` + nightly

- **Sketch**: o job `changes` passa a publicar `shared` e `unknown`; um arquivo de política versionado declara o conjunto `shared` (lockfiles, config de CI/gate/policy, toolchain) e é espelhado no workflow por um gate determinístico; arquivo sem domínio declarado cai em `unknown` e executa os jobs advisory; os jobs advisory também rodam em `schedule`; os quatro required continuam sem `if:` e sem `continue-on-error`. Para o autor de PR, o efeito observável é: docs-only pula o pesado, tocar `shared` roda full, arquivo sem domínio roda full, e há uma execução completa noturna.
- **Appetite**: small (dias) — opção **já implementada no worktree** [EV: `git diff` nesta data].
- **Trade-offs**: fecha `CI-01a` com risco baixo e sem tocar Tier 4; não entrega agregador, deploy com prova de gate, cache por pool nem seleção fina — esses itens ficam como DEFER documentado. O filtro `unknown` depende de uma lista de negações e o gate local usa regex/indentação em vez de parser YAML completo [EV: leitura dos arquivos].
- **Rabbit holes**: deriva entre `ci-path-policy.json` e `rust.yml` (mitigada pelo gate que falha em divergência); novos domínios de código fora da lista `unknown` (mitigado por nightly); divergência entre auditoria local e comportamento remoto do `dorny/paths-filter` [NV até canário].

## Recommendation

Recomendar **Opção C**, que é exatamente a opção já implementada no worktree e a candidata `CI-177a` escolhida no Bloco 5 com pontuação 4 × 5 × 4 × 3 × 4 = **960/3125** [EV: `.specify/memory/STATE.md`]. Ela atende às métricas do problema com o menor apetite: fecha `CI-01a`, preserva os quatro required, transforma o comportamento de "arquivo sem domínio" em execução completa e cria a rede noturna. A Opção A é insuficiente porque não muda o custo por PR; a Opção B é correta como horizontes futuros, mas depende de replay shadow e mexe na superfície de gates, fora do escopo autorizado. Recomendação é **formalizar o que já existe**, não reimplementar.

## Out of Scope (for the recommended option)

- Agregador único `if: always()` como required com preservação de nome de contexto — Tier 4 (contexto required/proteção); DEFER com motivo e gatilho.
- Alterar nomes de contexto required, branch protection, required checks, secrets ou credenciais — Tier 4; pare e escale ao operador.
- Deploy com prova de gate do mesmo SHA/árvore e promoção `dev→main` — Tier 4.
- Cache persistente local por pool de confiança, regras de save em push e release sem cache, e cache-breakers entre confianças — Tier 4.
- Seleção fina por teste como gate sem replay shadow com escape≈0 incluindo fault-injection.
- Provas canárias e medição pós-merge: fora da implementação, mas registradas como [NV] e need de verificação no validate.

## Assumptions to Validate

- `dorny/paths-filter@v4` interpreta a lista `unknown` com `**` e negações como "qualquer arquivo fora dos domínios declarados" — [NV] até canário.
- Em `schedule`, os jobs advisory executam por `github.event_name == 'schedule'` mesmo quando os outputs do `changes` são falsos; os required continuam rodando — [NV] até execução agendada real.
- PR docs-only (só `docs/**`, `specs/**`, `.specify/**` ou `**/*.md`) resulta em `ui`/`deps`/`shared`/`unknown` falsos e portanto pula os jobs advisory, com os required verdes — [NV] até canário.
- O cron `'17 3 * * *'` nos dois workflows não cria sobrecarga relevante nem conflito de concorrência — [NV].
- O gate `check_ci_path_policy.py` detecta divergência real entre política e workflow mesmo com formatação diferente — [NV] para mutação; PASS no estado atual é [EV].
