# Problem — 135: Gerador de Senhas Fortes e Provisionamento Local

## Problema Observado
1. Operadores e administradores enfrentam atrito e erros `422 validation` ao criar senhas compatíveis com os critérios do Flora (≥15 caracteres e 4 classes obrigatórias) tanto no First Seed Bootstrap quanto ao tentar cadastrar um novo usuário.
2. Não há caminho de UI nem suporte em `POST /api/v1/roles/members` para um administrador provisionar diretamente um novo usuário local com senha no workspace, bloqueando o onboarding self-hosted sem OIDC externo.
3. Um gerador ingênuo (`Math.random()`, módulo direto ou caracteres como `$`/aspas/homóglifos `0O1lI`) introduziria viés criptográfico, bugs em shell/dotenv ou falhas de transcrição.
