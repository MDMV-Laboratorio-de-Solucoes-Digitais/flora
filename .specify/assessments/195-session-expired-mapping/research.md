# Research — 195 401 de sessão expirada no form de senha

Fontes primárias (código em dev@e42ff6052, 2026-12-11):

- Dois 401s distintos no mesmo endpoint: (a) handler `change_password` com credencial errada ⇒ `Error::InvalidCredentials` ⇒ JSON 401 `{"error":"invalid_credentials"}` (error.rs); (b) extractor `AuthExtractor` com JWT/sessão inválida, expirada ou revogada ⇒ rejeição `(401, "Invalid or expired session")` em texto puro (extractors/auth.rs `verify_bearer_token`/`authenticate_bearer`, `Rejection = (StatusCode, String)`).
- O refresh usa um terceiro formato (`Error::SessionExpired` ⇒ JSON `session_expired`) — o ramo novo trata qualquer 401 cujo `error` JSON não seja `invalid_credentials` como problema de sessão, robusto aos três formatos.
- A página de login já lê `?error=` no `onMount` (hoje mostra sempre a mensagem SSO) — o parâmetro `session_expired` ganha mensagem própria sem mudar os demais códigos.
- `authState.logout()` limpa o estado local sincronicamente e ignora falha de rede — seguro para chamar com a sessão já morta no servidor.
