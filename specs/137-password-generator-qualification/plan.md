# Plan — 137: Qualificação e Hardening

1. Consolidar dossiê multilíngue, corrigir `specs/135-password-generator/spec.md` e gerar os 5 artefatos canônicos de `/speckit.assess` em `135-password-generator` e `137-password-generator-qualification` (`#471`).
2. Aplicar hardening frontend em `passwordGenerator.ts`, `PasswordGeneratorField.svelte`, `i18n/pt-BR.ts`, `i18n/index.ts`, `(auth)/+page.svelte` e testes unitários/E2E (`#472`).
3. Validar `check`, `lint`, `test:unit --project server`, `build`, `test:e2e`, atualizar Gist se aplicável e escrever R4/R7 (`0.22.0 -> 0.23.0`).
