# Checklist — 134: files na transação tenant

**Purpose**: revisão de qualidade dos requisitos antes da implementação.

## Requirements Quality

- [x] O problema e o consumidor estão nomeados (membro autenticado; seis rotas de arquivos).
- [x] O escopo e os não-objetivos estão explícitos (sem policies/FORCE/S3/frontend/deploy).
- [x] Os requisitos funcionais são testáveis e rastreáveis (FR-001..FR-014).
- [x] Os critérios de sucesso são mensuráveis (8 contratos, 148 testes, gate 11/92, prova GUC).
- [x] Edge cases de upload, quota, cross-org, soft-delete e limit estão listados.
- [x] Compatibilidade de DTO/rota/status/headers está declarada.
- [x] O risco de transação longa no upload tem mitigação explícita (staging fora da tx).
- [x] O escopo de RLS runtime está fora e sob autorização SE.
- [x] Não há dependência nova, migration, credencial ou required check alterado.
- [x] O piso `files=8` e o gate 11 legs/92 estão declarados.

## Architecture & Security

- [x] `TenantTx` é derivado apenas de `require_org()`.
- [x] Membership/workspace guards usam o mesmo executor da transação.
- [x] `set_config(..., true)` é a primeira instrução; `reassert()` antes do commit.
- [x] Erros preservam rollback e não revelam existência cross-org.
- [x] Upload não mantém conexão durante streaming.
- [x] Cleanup de staging é best-effort e não mascara o erro original.

## Tests & Operations

- [x] Contratos existentes cobrem upload/get/download/delete/list/quota.
- [x] A prova descartável cobre GUC ativo/ausente/cross-org/mutação/pós-commit.
- [x] O gate local e o CI remoto continuam sendo a autoridade.
- [x] O rollback é `git revert` sem force-push; policies descartáveis são limpas.
