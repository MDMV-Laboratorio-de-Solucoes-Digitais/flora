# Problem Definition: repaginação de CI/CD — Fase B2 (CI-177a)

- **Slug**: 177-ci-repaginacao-b2
- **Created**: 2026-12-08
- **Inputs used**: intake.md | research.md | `.specify/memory/STATE.md` (bloco 2026-12-08) | INBOX 2026-12-08

## Problem Statement

Autores de PR e mantenedores de CI do Flora pagam execuções advisory completas mesmo quando o diff não pode afetá-las, ao mesmo tempo em que o critério atual de seleção não reconhece explicitamente mudanças de configuração, gate, política e toolchain como relevantes — e não há uma execução completa periódica que sirva de rede quando a seleção falha. A baseline medida (8,75 min p50 por PR; 18,57 runner-min/PR em média, janela 2026-12-06→08) quantifica o custo atual [EV]; o efeito da seleção nova ainda não foi medido [NV].

## Affected Users & Stakeholders

- **Users**: autores de PR — esperam sinal advisory útil sem pagar jobs irrelevantes; hoje o consumo medido é 18,57 runner-min/PR [EV].
- **Users**: mantenedores de CI — precisam confiar que um PR que toca configuração de CI/gate/policy não perca o sinal dos jobs advisory [EV: `changes` em 6/50 execuções, `STATE.md`].
- **Stakeholders**: SWE/operador — decide autorizações Tier 4 (contexto requerido, proteção, secrets, deploy, cache entre confianças) [EV: INBOX].
- **Stakeholders**: revisor ACR e donos dos gates — precisam de evidência observável e de gates locais PASS antes de aceitar a mudança [EV: governança local registrada no INBOX e no `STATE.md`].

## Goals

- Reduzir runner-min/PR e duração p50 de PR sem alterar os quatro checks obrigatórios (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`).
- Fazer com que mudanças em configuração de CI/gate/policy, lockfiles e toolchain não sejam silenciosamente ignoradas pela seleção de jobs advisory.
- Fazer com que arquivos sem domínio declarado não resultem em skip implícito.
- Manter uma rede permanente de execução completa fora do fluxo de PR.
- Registrar explicitamente adiamentos que dependam de operador, com motivo e gatilho, em vez de silenciá-los.

## Non-Goals

- Alterar nome de contexto required, branch protection ou required checks (Tier 4).
- Alterar secrets, credenciais, deploy, promoção `dev→main` ou cache compartilhado entre pools de confiança (Tier 4).
- Substituir os gates locais existentes ou enfraquecer pisos, timeouts e proteções para obter verde.
- Introduzir agregador único `if: always()` com contexto required nesta fatia (depende de operador).
- Elevar seleção fina por teste a gate sem replay shadow com escape≈0 incluindo fault-injection.
- Reimplementar o que já foi alterado no worktree; esta fatia apenas documenta o estado implementado.

## Success Metrics

- `CI-01a` passa a `fechado`: conjunto `shared` versionado + fallback `unknown ⇒ full` + nightly, sem tocar required/protection/secrets/deploy/cache [EV: DoD registrado no `STATE.md`; implementação observada no worktree].
- Gate local determinístico `python3 scripts/ci/check_ci_path_policy.py` → PASS [EV: 7 checks, exit 0, 2026-12-08]; `python3 scripts/ci/check_deploy_workflows.py --self-test` → PASS [EV].
- `python3 scripts/ci/check_gate_integrity.py` e parse YAML completo: a executar no head do PR [NV].
- Canários: PR docs-only (pula pesado), PR com arquivo `shared` (roda full), PR vermelho plantado (agregador falha) — não executados nesta fatia [NV]; o terceiro depende de item Tier 4.
- p50 de duração e runner-min/PR após o merge, comparados a 8,75 min e 18,57 (baseline [EV]) — a medir [NV].

## Cost of Inaction

Manter a baseline medida: 8,75 min p50 por PR (n=50) e 18,57 runner-min/PR em média, com p50 por job de `e2e-browser` 8,68 min, `rust-build` 4,90 min e `db-tests` 4,57 min [EV]. Manter também a ausência de agregador e de baseline para o padrão novo [EV], e `CI-01a` aberta [EV]. Não há medição de quanto essa inação custa em minutos de desenvolvedor [NV].

## Open Questions

- [NEEDS CLARIFICATION: os canários serão executados antes do merge ou registrados como [NV] no validate?]
- [NEEDS CLARIFICATION: `check_gate_integrity.py` e parse YAML completo no head do PR — quem executa e onde fica a evidência?]
- [NEEDS CLARIFICATION: qual é o gatilho exato de autorização para os DEFER de Tier 4 (o INBOX/STATE registram "autorização explícita do SWE")]
- [NEEDS CLARIFICATION: o cron idêntico nos dois workflows gera execuções noturnas duplicadas e com qual custo? [NV]]
- [NEEDS CLARIFICATION: replay shadow com escape≈0 e fault-injection — critério e responsável ainda não definidos [NV]]
