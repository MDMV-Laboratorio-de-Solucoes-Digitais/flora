# Analyze — 186 (read-only)

- Equivalência provada por construção (fatias copiadas 1:1) + suíte completa verde sem tocar expectativas — qualquer deslize de ordem/conexão quebra contrato existente.
- `Permission::ALL` precisa casar o enum exatamente (teste unitário existente de contagem/legado em role.rs ajuda; o contrato /roles/me prova o conjunto de 27).
- Frontend continua espelhando listas (UX); a fonte de verdade do servidor passa a ser única.
