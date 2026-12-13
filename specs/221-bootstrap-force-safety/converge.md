# Converge 221 — bootstrap FORCE-safe (append-only)

- Desenho fiel à Option 2 do assess: 3 funções secdef novas (criar instalação, contar organizações, substituir hash incondicional), probe 11→14, grants nas duas superfícies.
- Ajustes pós-clippy registrados: handler extraído para `create_first_tenant` (limite de 100 linhas), struct `BootstrapCreated` em nível de módulo, `#[expect(too_many_arguments)]` estreito no helper, backticks em doc-comments — todos exigidos pelo gate pedantic, nenhum desvio de desenho.
- Comportamento preservado: respostas 201/409, payload do status, atomicidade (advisory lock dentro da função), semântica de recovery (substitui hash existente sem tocar `must_change_password`); wildcard expirado intocado e inalcançável.
- Pendente: CI remoto no head exato + ACR (tríade).
