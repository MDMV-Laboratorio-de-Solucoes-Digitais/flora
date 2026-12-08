# Define - 173

## Requisitos funcionais

- **FR-001**: o export MUST neutralizar campos de texto que começam com `= + - @` (prefixo `'`).
- **FR-002**: o import MUST restaurar um `'` inicial quando o próximo caractere for um dos neutralizados.
- **FR-003**: um valor sem prefixo de fórmula MUST passar inalterado; `'texto` MUST permanecer `'texto`.
- **FR-004**: o par MUST ser simétrico para todos os valores que o export neutraliza (teste de propriedade simples por lista de casos).

## Não-objetivos

Preservar títulos legítimos `'=x` (ambíguo por construção), outros separadores, outras entidades.

## Critérios de sucesso

- **SC-001**: `cargo fmt`/`clippy`/`test --workspace` verdes.
- **SC-002**: contrato de import prova `'=SUM(A1)` → tarefa `=SUM(A1)`.
- **SC-003**: gate autoritativo PASS sem mudança de piso.
