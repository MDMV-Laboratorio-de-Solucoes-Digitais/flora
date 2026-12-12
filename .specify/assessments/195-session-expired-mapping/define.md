# Define — 195 401 de sessão expirada no form de senha

- **Problema:** com a sessão expirada/revogada no meio do form (ex.: outra sessão rotacionou a senha e revogou esta — spec 193), o usuário lê "senha atual incorreta" e pode repetir a tentativa indefinidamente sobre uma sessão morta.
- **Sucesso verificável:** 401 sem `error:"invalid_credentials"` no form ⇒ logout local + `/login?error=session_expired` exibindo "Sua sessão expirou. Entre novamente."; 401 com o código do handler segue "Senha atual incorreta." (comportamento preservado, suíte existente).
- **Não-objetivos:** mudar o formato de rejeição do extractor (blast radius global), mapear o código `session_expired` no `CODE_TO_KEY` global do `backendErrorMessage` (escopo local ao form), alterar o backend.
