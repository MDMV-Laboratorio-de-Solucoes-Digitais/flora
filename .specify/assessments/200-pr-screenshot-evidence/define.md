# Define — 200 screenshots antes/depois obrigatórios em PRs de UI

- **Problema:** screenshots de ciclos com mudança de UI ficaram fora do repo/PRs — a evidência visual não é conferível por revisor/SWE nem sobrevive à máquina.
- **Sucesso verificável:** PNGs antes/depois versionados em `.specify/validations/{210,212,213,217}-*/captures/`; PR deste ciclo os embute com links relativos; comentários nos PRs #795/#804/#807/#817 apontando para os arquivos em `dev`; regra registrada no `AGENTS.md` (seção Frontend).
- **Não-objetivos:** recapturar ciclos sem mudança visual (209/211/214/215/216 backend/teste), embutir imagens binárias via API de anexos do GitHub (links para arquivo versionado resolvem a renderização).
