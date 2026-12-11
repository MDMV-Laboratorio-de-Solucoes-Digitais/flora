# Checklist — 192 UI de troca forçada de senha

- [x] FR-001 Flag persiste entre reloads; logout zera; login sem flag continua false
- [x] FR-002 Login sinalizado → `/change-password`; login normal inalterado
- [x] FR-003 Guards da página (sem sessão/sem flag) provados em teste
- [x] FR-004 Mismatch/fraca/igual recusados no cliente sem chamada de rede
- [x] FR-005 401 mostra "senha atual incorreta" e não derruba a sessão (sem lockSession)
- [x] FR-006 Sucesso limpa flag persistido e navega ao destino normal
- [x] FR-007 Navegação direta para `/tasks` com flag ligado é desviada pelo layout `(app)`
- [ ] FR-008 Suíte client verde no job required + captura real do fluxo anexada ao evidence
