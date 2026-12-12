# Define — 190 workspace export

- **Problema:** portabilidade/backup lógico por workspace não existe além do CSV de tarefas; sair/migrar exige acesso ao banco.
- **Sucesso (verificável):** membro da org baixa JSON completo e ordenado do workspace (metadados + membros + tarefas + notas + canais com mensagens + metadados de arquivos) em uma chamada `TenantTx`; não-membro recebe 403; workspace de outra org recebe 422; nada é truncado silenciosamente (loops completos provados por contrato).
- **Não-objetivos:** bytes de arquivos, DMs, importação do JSON (reimport é ciclo futuro), UI, streaming.
