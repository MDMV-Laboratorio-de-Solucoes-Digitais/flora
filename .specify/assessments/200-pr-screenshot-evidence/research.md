# Research — 200 screenshots antes/depois obrigatórios em PRs de UI

Fontes primárias (código em dev@66083c96d, 2026-12-11):

- Precedente na casa: ciclos 140/141 versionaram PNGs em `.specify/validations/<slug>/captures/*.png` — o mecanismo existe e é aceito; ciclos recentes divergiram para `/tmp` sem registrar o motivo no repo.
- O PR template (Anexo D do prompt de orquestração) já exige screenshots reais para mudança visível ao usuário; faltava enforcement na convenção do repo (`AGENTS.md`) e o arquivo versionado para o link relativo renderizar no GitHub.
- Pares antes/depois capturáveis hoje: login (antes, idêntico ao pré-210) × login com mensagem de sessão expirada (depois 213); settings sem seção (antes 212, `authMethod` ausente) × com seção; header de tarefas no build pré-217 (`9f2b96e81`) × import JSON concluído (217, PNG existente). Depois 210/212 já existem em `/tmp/opencode/{210,212,217}-shots/`.
