# Define - 171

## Requisitos funcionais

- **FR-001**: exportar as tarefas ativas de um workspace, com guard de membro e de workspace na org da sessão, como CSV com cabeçalho estável.
- **FR-002**: importar CSV multipart com `workspace_id` + arquivo; criar as tarefas válidas e reportar `{imported, skipped, errors}`.
- **FR-003**: validar título (1–255), descrição (≤5000), status conhecido; linhas inválidas são puladas com erro por linha, sem derrubar as demais.
- **FR-004**: o parser/serializador CSV MUST tratar vírgula, aspas e quebra de linha em campos citados e CRLF.
- **FR-005**: o frontend /tasks MUST oferecer exportar (download autenticado) e importar (seleção de arquivo + atualização da lista).

## Não-objetivos

Atribuído/ordem/IDs externos no import, upsert, import de JSON, streaming de arquivos gigantes.

## Critérios de sucesso

- **SC-001**: gates Rust verdes.
- **SC-002**: 2 contratos DB novos verdes em PG18.
- **SC-003**: gates frontend verdes.
- **SC-004**: gate autoritativo PASS (tasks 11 / 126).
