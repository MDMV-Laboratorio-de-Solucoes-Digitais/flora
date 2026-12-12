# Define — 199 UI de importação de tarefas em JSON

- **Problema:** o endpoint JSON de importação só é alcançável por cliente HTTP; o usuário da interface só tem o import CSV.
- **Sucesso verificável:** botão "Importar JSON" (mesmas condições do CSV) abre seletor de `.json`; arquivo válido importa via endpoint 198 e a página mostra o resumo (`N tarefa(s) importada(s), M ignorada(s).`) com erros por item e recarrega o board; JSON inválido/forma errada mostra erro pt-BR sem chamar a API.
- **Não-objetivos:** arrastar-e-soltar, preview antes de importar, mudar o fluxo CSV, `assignee_id` no payload.
