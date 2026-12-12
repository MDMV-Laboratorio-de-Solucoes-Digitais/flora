# Research — 203 aviso de sessões encerradas na troca de senha

Fontes primárias (código em dev@ead96c25c, 2026-12-12):

- `PasswordChangeForm` já lê o corpo nos ramos de erro (`readError`) mas no sucesso descarta a resposta e chama `onsuccess()` sem argumentos — o `revoked_sessions` da spec 197 está disponível no mesmo JSON 200.
- `PasswordChangeSettings` confirma com `role="status"` e texto único; a página forçada navega no sucesso (contagem não tem onde aparecer ali — o aviso pertence ao settings).
- O i18n já tem `format()` para marcadores `{revoked}` (padrão de `tasks.imported`).
- E2E de prova precisa de 2 sessões do mesmo usuário: bootstrap+provisionamento via API no próprio teste (org descartável própria, sem tocar o mundo seed da alice) e segundo login via API para criar a sessão que será revogada.
