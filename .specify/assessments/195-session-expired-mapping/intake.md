# Intake — 195 401 de sessão expirada no form de senha (bug, fluxo paralelo)

- **Origem:** advisory repetido em três ACRs independentes (#798, #801, #804): no `PasswordChangeForm`, um 401 de sessão expirada/revogada (extractor) é reportado como "senha atual incorreta".
- **Comportamento atual:** o submit mapeia qualquer 401 para `error.changePasswordCurrentWrong` olhando só o status.
- **Esperado:** sessão inválida ⇒ logout local + volta ao login com mensagem de sessão expirada; senha atual errada (handler) segue com a mensagem atual.
- **Preserved:** contrato do handler (401 `invalid_credentials` ⇒ atual incorreta), validações de cliente, fluxos forçado e voluntário, respostas 422/outras.
