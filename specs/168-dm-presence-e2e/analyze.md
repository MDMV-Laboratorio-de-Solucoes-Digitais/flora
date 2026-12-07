# Analyze - 168

- **FR-001 → T001 → plan**: coberto; a espera usa o sinal de catchup com cursor `after`.
- **FR-002 → T002**: asserção `Offline` e timeout inalterados; nenhum reload adicional.
- **FR-003 → T002**: diff restrito a um arquivo de teste; sem produto, gate ou retry.
- **SC-001..003 → T003..T005**: verificáveis.
- **Não-objetivos**: nenhum conflito com o 167 (produto) nem com o `playwright.config.ts` (retries 0).
- **Consistência**: 0 contradições; nenhuma clarificação necessária (R3 = 0).
