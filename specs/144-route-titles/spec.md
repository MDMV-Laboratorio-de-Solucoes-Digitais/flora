# Spec - 144: Título por rota e mailto com destinatário

## Requisitos

- **FR-001**: cada rota pública/autenticada define seu próprio `<title>` (sufixo `· Flora`), no SSR e na navegação client-side.
- **FR-002**: `/` mantém "Flora Workspace — código aberto para a sua empresa" também após navegação client-side a partir de `/login`.
- **FR-003**: nenhum `<title>` estático no `app.html`; nenhuma rota depende de fallback.
- **FR-004**: os três CTAs de email usam `mailto:contato@mdmv.com.br` preservando assunto e corpo.
- **FR-005**: smoke `seed-flow` valida títulos nas navegações existentes e o caso `/login` -> `/`.

## Não-objetivos

Títulos por entidade (canal/tarefa), i18n dos títulos, página de erro com título próprio, mudanças de backend.
