# Checklist — 143: Respostas de thread visíveis após exclusão do pai

- [x] `FR-001`–`FR-005` mapeados a arquivos e critérios verificáveis.
- [x] Sem backend, migration ou mudança de contrato HTTP; dados das respostas não são alterados.
- [x] Svelte 5 Runes (`$derived`), TS estrito, sem `any`, sem `console.log`; lint unicorn (booleanos com prefixo) respeitado.
- [x] Acessibilidade: seção rotulada, sem novos controles interativos, axe sem achados em `/channels`.
- [x] Rollback: revert do merge; comportamento anterior volta (respostas órfãs deixam de ser renderizadas).
