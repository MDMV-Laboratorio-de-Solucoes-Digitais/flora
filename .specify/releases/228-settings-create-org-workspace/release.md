# Release: 228 — Settings: criar organização e workspace com retorno real

## SemVer

**PATCH** proposto (workspace hoje `0.40.0` → `0.40.1`): correção de defeito sem mudança de contrato público nem de API. A tag é ato humano/SE (release workflow draft + SBOM); este documento é o registro, não a tag.

## Changelog (ligando FR/T/bug)

- **fix(settings):** criação de organização pela tela de configurações envia `{name, slug}` ao endpoint canônico e informa sucesso/erro (`FR-001`, `FR-002`, `FR-004`; T002; bug `settings-create-org-workspace`).
- **fix(settings):** criação de workspace informa confirmação ou a mensagem traduzida do backend em vez de silêncio (`FR-003`, `FR-004`; T004).
- **feat(i18n):** chaves `workspace.created` e `error.createWorkspace`.
- **test(frontend):** specs de browser para os dois formulários (`FR-006`; T003, T005).

## Rollback

Reverter o PR (2 componentes + i18n + specs); nenhum dado, migration ou contrato de API é tocado.

## Comunicação

Nota no próximo relatório de ciclo: "Settings agora informa o resultado de criar organização/workspace (bug do usuário: botões sem retorno)". Em produção somente após a promoção `dev→main` mesclada pelo SWE (PR de promoção #979 fica atualizado com este merge no head `dev`).
