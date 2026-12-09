# Source eixo: prior-art-interna

- **Pergunta**: o que assessments/specs anteriores já decidiram sobre tema `system`, seleção de organização, membros com senha gerada e password recovery — e o que segue em vigor?
- **Responsável**: subagente explore `ses_da496c45dffeR1cJFz8M91rz0u`; conferência do orquestrador nos arquivos de 121/122 lidos integralmente.
- **Selos**: `[EV]` lido em 2026-12-09 (HEAD `2b5eb8d85`).

## Achados

- **Tema `system`** — `[EV]` Decisão anterior: só `light|dark` em `flora.theme`; modo `system` com `matchMedia` dinâmico **explicitamente fora de escopo** — `121-settings-theme-selector/define.md:7,12`, `decision.md:32` (verificado pelo orquestrador), `specs/121-…/spec.md:7-8` (FR-001/FR-002). Status: em vigor; grep em `specs/` por `matchMedia|prefers-color-scheme` = 0. Clarificação pendente registrada em 121: se `system` for adotado, mudar bootstrap de `app.html` ou só a store (`121/decision.md:34`).
- **Seleção de organização** — `[EV]` 007 decidiu seleção explícita pós-login com membership validada, sessão antiga revogada e `jti` rotacionado (`007/…/concept.md:16-20`, `decision.md:31-33`); UX de frontend foi **deferida** e depois entregue em 009 (spec `009-…:12,20,27`), sem nunca introduzir auto-seleção. Status: backend em vigor; deferral de UI parcialmente superseded por 009/012.
- **Membros + senha gerada** — `[EV]` 122 entregou membros só para usuário já registrado (SMTP/invite fora); 135/137 estenderam: provisioning atômico com `password` opcional, novo e-mail → `201`, e-mail existente com senha → `409` anti-takeover (`135/decision.md:30-31`, `specs/135-…:21-31`). `must_change_password` no primeiro login ficou **deferida (Phase 2)** — até lá, o admin vê a senha inicial (`135/problem.md:40`, `concept.md:18,39`).
- **Password recovery** — `[EV]` 098: recovery só do admin de bootstrap via env temporário na inicialização, sobrescrevendo hash mesmo existente; explicitamente **sem** "esqueci minha senha" por e-mail, sem API pública de troca e sem nova UI (`098/define.md:86-94`, `shape.md:7-26`); estendida por 100 (wildcard) e 107 (one-shot). Status: em vigor como caminho operacional de emergência, não como fluxo de produto.
- `[EV]` Nenhum dos ciclos acima decidiu: padrão `system`, auto-seleção com org única, reset de senha por admin de organização, ou erro de form junto ao botão — os quatro são lacunas, não regressões de contrato entregue (exceto o `409` anti-takeover, que é contrato).

## Destino da NC

- NC-1/NC-2/NC-3: completa o quadro — cada comportamento observado em produção corresponde a decisão anterior de escopo (121/007) ou a ausência deliberada (135/137/098), nunca a regressão silenciosa.

## Lacunas

- `[NV]` Discussões fora de `.specify/assessments` + `specs/` (issues/PRs) não varridas neste eixo.
