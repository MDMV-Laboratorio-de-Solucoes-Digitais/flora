# Intake - 145: Validação do pai de thread ao responder

- **Slug**: `145-thread-parent-guard` · **Data**: 2026-12-02
- **Origem**: auditoria do handler `post_message` (`flora-api/src/routes/channels.rs`): `thread_id` é aceito sem verificar existência, organização, canal ou se o pai é raiz.
- **Objetivo**: rejeitar pai inexistente, de outra organização, de outro canal, excluído ou que já é resposta; preservar o fluxo válido de resposta.
