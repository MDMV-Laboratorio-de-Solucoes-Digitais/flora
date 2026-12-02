# Intake — 142: Landing pública da Flora e separação do login (`/login`)

- **Slug**: `142-landing-page`
- **Data**: 2026-12-02
- **Origem**: trabalho herdado do branch `feature/landing-page` (commits `b6f0efb4`, `fff00ba5`, `31858dce`, `80fc91f3`, `48738a0a`, autoria Luís Felipe Mesquita Granja), classificado anteriormente como `desconhecido` e agora herdado por instrução explícita do SWE. O branch estava limpo, sem PR, 5 commits à frente do merge-base `2680489c53`; o merge com `github/dev@b6aace9854` foi feito nesta worktree.
- **Problema observado**:
  1. A raiz `/` servia o formulário de login/bootstrap; não existia superfície pública de marketing. Um decisor de PME que chegasse ao domínio via uma URL de login não encontrava posicionamento, nem caminho para avaliar/baixar/contratar.
  2. Não havia separação entre “entrar” e “conhecer o produto”: links de retorno, `logout` e invalidação de sessão apontavam todos para `/`.
  3. Nenhum artefato SDD/validação existia para o trabalho.
- **Apetite**: `medium` (frontend-only; 12 componentes novos + 1 rota + move de rota + tokens de tipografia/cor; sem backend, sem migration).
