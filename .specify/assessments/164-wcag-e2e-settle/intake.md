# Intake - 164 WCAG e2e flake

- **Problema**: o job advisory `e2e-browser` falhou no run push 47620702153 com `color-contrast [serious]` no botão submit do composer em `/dms (conversation selected)`, e passou no run de PR 47620742207 no mesmo head (docs-only). O audit em `seed-flow.e2e.ts:480` roda sem `settleAnimations()` logo após `fill` habilitar o botão; a transição de 150ms (`transition-all`) cruza ~1,3:1 no meio do caminho entre estados que passam (5,87:1 habilitado, 5,58:1 desabilitado).
- **Consumidor**: quem confia no sinal do e2e (CI/devs) — falso-vermelho intermitente corrói o gate advisory.
- **Decisão de porta (operador, 2026-12-06)**: a prova local roda em porta alternativa via `E2E_API_ORIGIN` (default `:3000` inalterado), sem parar o `tirateimafc` local na `:3000`.
