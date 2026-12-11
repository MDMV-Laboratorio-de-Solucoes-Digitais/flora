# Shape — 200 screenshots antes/depois obrigatórios em PRs de UI

1. **Capturas novas** (stack local da worktree + API atual; build pré-217 em worktree separada p/ o "antes" do header): `before-login.png` (210/213), `after-session-expired.png` (213), `before-settings.png` (212), `before-tasks-header.png` (217, build `9f2b96e81` na porta 4174).
2. **Reuso dos depois existentes**: cópias de `/tmp/opencode/{210,212,217}-shots/*.png` para os mesmos diretórios `captures/`.
3. **Conferência visual** de cada PNG antes do commit (leitura da imagem).
4. **Regra no AGENTS.md** (Frontend): PR de UI/UX/design exige screenshots antes/depois no corpo do PR, arquivos versionados em `validations/<slug>/captures/` e embutidos por link relativo.
5. **PR do ciclo** embutindo os pares; comentários pós-merge nos PRs antigos com URLs `blob/dev/...`.
