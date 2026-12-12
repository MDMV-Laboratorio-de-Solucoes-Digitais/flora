# Evidence — 218 screenshots antes/depois obrigatórios em PRs de UI (spec 200)

- Base: `github/dev@66083c96d`; branch `docs/218-pr-screenshots`; data: 2026-12-11.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: heads + `gh pr view 819` | #819 OPEN na fila do SWE (intocado); `dev` já contém a `main` (ancestral via #818); ledger 217 `done`+escalação | PASS |
| 1 | Capturas novas (script Playwright, builds atual :4173 e pré-217 :4174) | `CAPTURE PASS`: login limpo; login com "Sua sessão expirou. Entre novamente."; settings sem seção (assert count==0 do heading Senha); header pré-217 sem "Importar JSON" (assert count==0, com Importar CSV visível após auto-select real) | PASS |
| 1b | Incidente de captura 217-antes | 1ª e 2ª tentativas saíram com botões de import ocultos (permissões ainda não carregadas / sessão sem org real por merge só-client-side); 3ª rodada com auto-seleção real de org no build antigo produziu o par correto | PASS |
| 2 | Conferência visual dos PNGs novos (5) + versionamento (10 arquivos) | login antes/depois-213, settings antes/depois, header antes — todos conferidos por leitura da imagem; depois existentes copiados de `/tmp/opencode/{210,212,217}-shots/` | PASS |
| 3 | Regra no AGENTS.md | bullet na convenção Frontend exigindo antes/depois embutidos em PRs de UI (arquivos em `validations/<slug>/captures/`) | PASS |
| 4 | Gates/CI do PR + ACR | [NV] até o PR | PENDING |
