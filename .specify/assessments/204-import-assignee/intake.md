# Intake — 204 assignee_id no import de tarefas (follow-up da spec 198)

- **Origem:** follow-up nomeado no PR #814/ciclo 216: payload v1 do import (CSV e JSON) não tem `assignee_id` — tarefas importadas nascem sempre sem responsável, ao contrário do create unitário.
- **Estado:** `ValidatedImportRow` carrega só título/descrição/status; criação nos dois handlers nunca seta `assignee_id` nem notifica.
