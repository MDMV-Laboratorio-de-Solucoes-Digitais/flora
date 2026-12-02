# Validate - 144: Título por rota e mailto com destinatário

- **Data**: 2026-12-02 · **Veredito**: go
- **Escopo**: FR-001..FR-005.
- **Evidência**: `.specify/validations/144-route-titles/evidence.md` (sonda 30/30; check 0/0; eslint limpo; unit 117; build ok).
- **Riscos residuais**: rota nova sem `<title>` cai no comportamento padrão do navegador (sem fallback estático); coberto por convenção e pelo smoke. Nenhuma mudança de backend.
