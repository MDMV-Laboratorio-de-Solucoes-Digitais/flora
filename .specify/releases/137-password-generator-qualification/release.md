# Release — 137: Qualificação SpecKit Assess e Hardening UX/WCAG do Gerador de Senhas

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.22.0 → 0.23.0` — MINOR na linha documental de releases (os manifests permanecem em `0.1.0` até o SWE decidir o bump/tag). Qualificação completa do pipeline `/speckit.assess` e hardening UX/WCAG/anti-lockout no frontend sem migrations nem alteração de API.

## Changelog

- `T-001` (`#471`): Dossiê multilíngue (13 jurisdições / 11 idiomas), 13 benchmarks/concorrentes, skills via `npx skills find`/`use`, matriz `ADOPT/ADAPT/DEFER/AVOID/REJECT`, artefatos canônicos `/speckit.assess` (`intake.md`, `research.md`, `problem.md`, `concept.md`, `decision.md`) em `135` e `137`, e correção de `specs/135-password-generator/spec.md`.
- `T-002` (`#472`): `canSubmitGeneratedBootstrapPassword` + checkbox condicional anti-lockout em `(auth)/+page.svelte`, live region persistente + `await tick()` + reset em edição manual + `data-protonpass-ignore`/`data-form-type="other"` em `PasswordGeneratorField.svelte`, separação i18n `memberPasswordValidation` vs `adminPasswordValidation` e novos testes unitários.

## Evidência de aceite

Ver `.specify/validations/137-password-generator-qualification/evidence.md` e `validate.md`.

## Rollback

1. Reverter os commits do PR do ciclo `137-password-generator-qualification` em `dev` via `git revert` explícito (sem force-push).
