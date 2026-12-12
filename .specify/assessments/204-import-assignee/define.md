# Define — 204 assignee_id no import de tarefas

- **Problema:** importações em bulk (CSV/JSON) não preservam o responsável — tarefa importada de um export com assignee perde o dono.
- **Sucesso verificável:** item com `assignee_id`/coluna válida cria a tarefa com esse responsável (e notifica best-effort como o create); assignee de outra org ou UUID inválido (CSV) não cria a tarefa — guard aborta a requisição inteira (422) ou a linha é pulada com mensagem (CSV), respectivamente.
- **Não-objetivos:** mudar o payload fora do campo novo, notificações síncronas obrigatórias (best-effort como no create), UI (payloads atuais sem o campo seguem válidos).
