# Define — 206 responsável no import CSV

- **Problema:** importar CSV pela tela com o seletor preenchido não atribui ninguém — a assimetria JSON×CSV registrada na spec 205.
- **Sucesso verificável:** CSV sem coluna (ou com célula vazia) + campo `assignee_id` no multipart cria as tarefas com esse responsável sob os guardas da spec 204; célula com UUID explícito continua vencendo; UUID inválido no campo ⇒ 422 sem criar nada; sem o campo, comportamento atual intacto.
- **Não-objetivos:** reescrever CSV no cliente, mudar a semântica da coluna, aplicar o formulário a linhas com célula inválida.
