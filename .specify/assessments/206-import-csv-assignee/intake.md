# Intake — 206 responsável no import CSV (assimetria da spec 205)

- **Origem:** follow-up registrado no ciclo 223: o seletor "Responsável no import" vale só para o JSON; no CSV o arquivo precisa trazer a coluna `assignee_id` — quem importa uma planilha simples (só título) não atribui pela tela.
- **Estado:** handler `import_tasks` lê só `workspace_id` + `file` do multipart; a UI anexa só esses dois campos ao subir o CSV.
