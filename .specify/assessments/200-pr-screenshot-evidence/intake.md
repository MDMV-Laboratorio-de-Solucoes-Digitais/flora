# Intake — 200 screenshots antes/depois obrigatórios em PRs de UI (regra do operador)

- **Origem:** instrução explícita do operador: PRs que alteram UI/UX/design/engenharia de interface exigem screenshot demonstrando as alterações — antes e depois.
- **Estado:** ciclos 210/212/213/217 capturaram screenshots reais, mas só em `/tmp/opencode/<ciclo>-shots/` (local, efêmero), referenciados por texto nos `evidence.md`. Nenhum PNG está no repo nem embutido nos PRs — o revisor/SWE não tem como conferir a mudança visual a partir do PR.
