# Research — 197 eventos de auditoria de autenticação

Fontes primárias (código em dev@86bcb2b99, 2026-12-11):

- `password_login` (auth.rs): um único ponto de rejeição agrega usuário desconhecido, inativo, sem hash e senha errada no mesmo 401 anti-oracle — o motivo interno é computável sem vazar nada (a resposta não muda).
- `change_password`: `revoke_all_for_user_except_jti` devolve a contagem, hoje ligada a `_revoked_count` e descartada; o flag pré-troca está em `user.must_change_password` antes do CAS.
- Padrão de log do crate: `tracing::error!(error = %error, "...")` qualificado (7 usos no arquivo) — eventos novos seguem o mesmo estilo, campos primitivos (`user_id` como `%` Display, contadores, `bool`), nunca e-mail/senha/hash.
- O contrato da spec 193 já constrói o cenário de 1 sessão revogada — basta asseverar o campo novo na resposta existente (sem teste novo, piso intacto).
