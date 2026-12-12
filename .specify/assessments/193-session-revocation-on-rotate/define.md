# Define — 193 revogação de sessões na troca de senha

- **Problema:** quem conhecia a senha inicial (admin provisionador ou sessão roubada dela derivada) mantém sessões vivas após a rotação forçada — o controle das specs 191/192 vaza pela porta das sessões pré-troca.
- **Sucesso verificável:** troca bem-sucedida mantém apenas a sessão que rotacionou; outra sessão do mesmo usuário recebe 401 no refresh; rotação concorrente com hash esperado velho é recusada pelo CAS sem gravar nada.
- **Não-objetivos:** revogação em outros eventos (logout global, troca por admin, reset) — só o fluxo `change-password`; nenhuma mudança de contrato HTTP da resposta (segue `{must_change_password:false}`); WebSocket já cai na revalidação periódica existente.
