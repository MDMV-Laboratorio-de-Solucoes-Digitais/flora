# Analyze 211 — IdP claim hardening (gate pré-implementação, read-only)

Cobertura FR→T:
- FR-001 → T001 (const + branch no validate reusando o resolvedor; units varrendo a lista) ✓
- FR-002/FR-003 → T002 (assert de sessão no contrato existente + fase não-mapeada como segundo login no mesmo fn; piso inalterado) ✓
- FR-004 → T003 (`login()` limpa workspace; precedente interno idêntico em `setOrganization`) ✓
- FR-005 → T004 (leg `auth` completa + units pré-existentes verdes sem edição de asserts) ✓

Consistência/segurança: nomes reservados são exatamente os campos tipados de `IdTokenClaims` — o flatten nunca os sombreia, então rejeitar na config só troca silêncio por fail-fast, sem mudar nenhum caminho bem-sucedido (quem já opera com nome comum não é afetado; quem opera com nome reservado hoje tem feature morta silenciosa). A fase não-mapeada exercita o mesmo `None` do resolver já coberto indiretamente pelo caso não-membro, agora pinado diretamente. Limpar `workspaceId` no `login()` é seguro: callers de produção são só autenticações frescas (callback + senha); `setSession` delega a `login()` sem callers de produção; o servidor já rejeita seletor cross-org (422), então nada de segurança depende de reter o valor. Nenhum path colide com a sessão concorrente `rt004b-flip` (bugs/d15 + script HITL) — paths disjuntos confirmados por diff.

Veredito: consistente — liberar para implement (T001→T005).
