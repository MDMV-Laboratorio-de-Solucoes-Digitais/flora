# Define - 172

## Requisitos funcionais

- **FR-001**: criar/editar/excluir nota apenas por membro do workspace, com org vinda da sessão e workspace validado.
- **FR-002**: listar notas ativas de um workspace e ler uma nota por id, sem vazar outra org.
- **FR-003**: validar título (1–255) e conteúdo (≤ 50.000), com erros 422 por campo.
- **FR-004**: exclusão é suave (`is_deleted`) e some da listagem/leitura.
- **FR-005**: a UI `/notes` lista, cria, edita (com preview markdown seguro) e exclui notas.

## Não-objetivos

CRDT/colaboração, versões, anexos, pastas, compartilhamento fino.

## Critérios de sucesso

- **SC-001**: gates Rust verdes.
- **SC-002**: contratos DB novos (CRUD + isolamento) verdes em PG18.
- **SC-003**: gates frontend verdes, incluindo o teste de escape do renderer.
- **SC-004**: gate autoritativo PASS com a nova leg `notes`.
