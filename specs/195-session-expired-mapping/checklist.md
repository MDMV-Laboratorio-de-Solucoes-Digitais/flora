# Checklist — 195 401 de sessão expirada no form de senha

- [x] FR-001 401 `invalid_credentials` segue "Senha atual incorreta." (teste existente verde)
- [x] FR-002 401 texto puro ⇒ logout local (token nulo) + goto `/login?error=session_expired` nas duas superfícies
- [x] FR-003 Login com o parâmetro exibe "Sua sessão expirou. Entre novamente."; sem parâmetro, comportamento atual
- [x] FR-004 422/policy/mismatch inalterados (suíte verde); nenhum arquivo backend no diff
- [x] FR-005 Suítes server+client verdes no job required
