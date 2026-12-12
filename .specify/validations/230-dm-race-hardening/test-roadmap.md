# Test roadmap — 230 DM race hardening (spec 212)

Head sob teste: `feat/230-dm-race-hardening` (base `github/dev@98f642b56b`).
Pré-condições: Bun (frontend); nenhum serviço novo (sem diff Rust/DB).
Rollback: reverter o merge do PR (nenhum estado persistido).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run check` (apps/frontend) | svelte-check 0 erros/0 avisos | sim |
| 2 | `bun run lint` | limpo (prettier+eslint) | sim |
| 3 | `bun run test:unit -- --run --project server` | **159 passed** (helpers de DM intactos; nenhum unit novo — races são de componente) | sim |
| 4 | `bun run build` | OK | sim |
| 5 | Inspeção estrutural das 3 janelas (catch-up deferido+re-disparo; drenagem pós-tick síncrona; compensação no erro) | cada janela nomeada na spec fechada por construção; fluxos normais sem diff observável | manual |
| 6 | `python3 scripts/ci/check_gate_integrity.py` + `check_ci_path_policy.py` | PASS (**166**, pisos inalterados — diff é só frontend) | sim |
| 7 | Capturas antes/depois | **N/A justificado**: fluxo normal pixel-idêntico; a correção é de timing sob concorrência (não reproduzível de forma determinística em screenshot) — prova estrutural + suíte verde | não (dispensa registrada) |

Evidência em `evidence.md` (tabela passo→comando→saída→PASS/FAIL) com head SHA do código.
