# Define — 194 troca voluntária de senha em settings

- **Problema:** usuário com senha local não tem como rotacioná-la por iniciativa própria no Flora; a credencial só troca quando um admin a força.
- **Sucesso verificável:** settings mostra a seção "Senha" somente para sessões autenticadas por senha/bootstrap; o form (o mesmo da troca forçada) valida no cliente, submete via endpoint existente, e confirma em pt-BR na própria página; OIDC/sem método ⇒ seção ausente.
- **Não-objetivos:** detecção retroativa do método para sessões antigas (default oculto), troca por usuários OIDC (sem senha local por construção), mudanças no backend ou no fluxo forçado.
