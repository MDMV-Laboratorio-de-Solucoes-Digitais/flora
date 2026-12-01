# Spec — 137: Qualificação SpecKit Assess e Hardening UX/WCAG do Gerador de Senhas

## Requisitos Funcionais
- **FR-001 (`#471`)**: Alinhar `.specify/assessments/135-password-generator/` e `.specify/assessments/137-password-generator-qualification/` 100% ao schema canônico `/speckit.assess.{intake,research,define,shape,decide}` e consolidar o dossiê multilíngue (13 jurisdições, 13 benchmarks, `npx skills find`/`use` e matriz `ADOPT/ADAPT/DEFER/AVOID/REJECT`).
- **FR-002 (`#472`)**: Adicionar trava condicional anti-lockout (`canSubmitGeneratedBootstrapPassword`) no First Seed Bootstrap quando a senha for gerada pelo botão (exigindo *Copiar senha* ou checkbox explícito de confirmação).
- **FR-003 (`#472`)**: Hardening de `PasswordGeneratorField.svelte`: live region `role="status"` persistentemente montada no DOM (`sr-only` quando vazia), `await tick()` antes de `select()` no fallback de cópia, reset de `isCopied` em edição manual, anúncio de `Mostrar`/`Ocultar` sem expor a senha, `autocapitalize="off"`/`spellcheck={false}`, e `data-protonpass-ignore="true"` + `data-form-type="other"` em `mode="admin-provision"`.
- **FR-004 (`#472`)**: Paridade pt-BR/i18n (`memberPasswordValidation` distinto de `adminPasswordValidation`, `organizationNameValidation`, `adminEmailValidation`, aviso de histórico de clipboard) e `min-h-screen` + `type="button"` em `(auth)/+page.svelte`.
