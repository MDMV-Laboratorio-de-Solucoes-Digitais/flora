# Validate - 143: Respostas de thread visíveis após exclusão do pai

- **Data**: 2026-12-02
- **Veredito**: go
- **Escopo validado**: FR-001..FR-005 (`T001`-`T003`).

## Evidência

- Testes/verificações: `.specify/validations/143-orphan-replies/evidence.md` (sonda 9/9, unit 117/117, check/lint/build verdes em `e866d690` + mudanças).
- Captura: `.specify/validations/143-orphan-replies/captures/orphan-replies.png` (versionada).
- Correções de promoção do ciclo 142 (título da landing, rollback do deploy) cobertas pela mesma sonda e pelo mesmo PR.

## Riscos residuais

- Respostas órfãs continuam sem controles de editar/excluir (fora de escopo; documentado na spec).
- Sem mudança de backend/contrato; risco de regressão restrito ao frontend do chat.
