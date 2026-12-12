# Define — 203 aviso de sessões encerradas na troca de senha

- **Problema:** quem troca a senha não sabe que (nem quantas) outras sessões foram encerradas — informação de segurança sem superfície.
- **Sucesso verificável:** sucesso em settings com `revoked_sessions > 0` exibe "Senha alterada com sucesso. N outra(s) sessão(ões) foi(ram) encerrada(s) para sua segurança."; com 0/ausente, a mensagem atual (preserved); fluxo forçado inalterado.
- **Não-objetivos:** mudar o contrato da API (campo já existe), avisar sessões revogadas sobre o ocorrido (elas só recebem 401), exibir a contagem na página forçada.
