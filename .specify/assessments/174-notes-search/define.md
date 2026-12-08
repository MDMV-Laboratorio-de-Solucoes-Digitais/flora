# Define - 174

## Requisitos funcionais

- **FR-001**: a busca MUST retornar notas ativas do workspace da organização, com snippet de título+conteúdo.
- **FR-002**: o filtro `type` MUST aceitar `note`/`notes` sem quebrar os tipos existentes.
- **FR-003**: notas de outra org ou excluídas MUST NOT aparecer.
- **FR-004**: o frontend MUST rotular o tipo `note` em pt-BR.

## Não-objetivos

Ranking semântico, highlights, Meilisearch.

## Critérios de sucesso

- **SC-001**: gates Rust verdes.
- **SC-002**: contrato DB de busca por nota verde em PG18 (leg `search` 8 → 9).
- **SC-003**: gate autoritativo PASS (129).
- **SC-004**: frontend check/lint/unit verdes.
