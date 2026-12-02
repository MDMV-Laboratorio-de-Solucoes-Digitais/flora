# Validate - 145: Validação do pai de thread

- **Data**: 2026-12-02 · **Veredito**: go
- **Escopo**: FR-001..FR-004.
- **Evidência**: `.specify/validations/145-thread-parent-guard/evidence.md` (3/3 novos contratos, leg messaging 9/9, gate PASS 99).
- **Riscos residuais**: respostas a mensagem excluída agora retornam 422 (comportamento intencional); frontend já só oferece "Responder" em raízes.
