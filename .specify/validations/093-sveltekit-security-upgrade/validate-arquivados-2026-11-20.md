# Validation: SvelteKit Security Upgrade — migração de configuração v3

**Slug**: `093-sveltekit-security-upgrade`
**Branch**: `feature/093-sveltekit-security-upgrade`
**Date**: 2026-11-20
**Fonte primária**: https://svelte.dev/docs/kit/migrating-to-sveltekit-3
**Referência**: `specs/093-sveltekit-security-upgrade/tasks.md` (T007–T009)

## Contexto

A elevação para `@sveltejs/kit@3.1.1` (T004/T005) tornou `svelte.config.js` inválido: `check` e `build` falham com `config_file_unsupported`. O SvelteKit 3 exige que a configuração seja passada ao plugin `sveltekit()` em `vite.config.*`, e não gera mais o alias `$lib` automaticamente. Este documento registra a migração exigida e a evidência **esperada** dos gates após a correção.

## Migração registrada

| Item | Antes (kit 2) | Depois (kit 3) | Task |
|---|---|---|---|
| Local da configuração | `svelte.config.js` (`config.kit.*`) | opções de nível superior do plugin `sveltekit(...)` em `vite.config.*` (ex.: `adapter`, `compilerOptions`) | T007 |
| Arquivo de config | `svelte.config.js` presente | removido — nenhuma leitura de `svelte.config.js` por `check`/`build` | T007 |
| Alias `$lib` | gerado automaticamente pelo SvelteKit | preservado via alias explícito (Vite `resolve.alias` + `paths` do tsconfig); base **não** renomeada para `#lib` | T008 |

### Decisão sobre `$lib`

O guia oficial substitui `$lib` por `#lib` (declarado em `imports` do `package.json`, com extensões nos imports). Por decisão do Main, **mantemos `$lib`** com alias explícito e **não renomeamos a base**. Isso evita tocar nos imports da aplicação; a compatibilidade do alias é verificada por `check`/`build`.

## Evidência esperada dos gates (após a correção)

Os comandos abaixo correspondem aos scripts de `package.json` do projeto. A evidência é a esperada; os gates **não foram executados** na redação deste documento (subagentes não rodam gates). O executor deve substituir "a verificar" pela saída/exit code real.

| Gate | Comando | Evidência esperada | Status |
|---|---|---|---|
| `check` | `npm run check` | exit 0; sem `config_file_unsupported`; `svelte-check`/TypeScript sem erros, com `$lib` resolvendo via alias explícito | a verificar |
| `lint` | `npm run lint` | exit 0; nenhum erro de lint introduzido pela mudança de configuração | a verificar |
| `test` | `npm run test` | exit 0; suíte existente passa; comportamento da aplicação inalterado (FR-005 / SC-002) | a verificar |
| `build` | `npm run build` | exit 0; `sveltekit()` em `vite.config.*` carrega a config (adapter-node) sem `svelte.config.js`; bundle gerado | a verificar |

## Critérios de aceitação da validação

1. `check`, `lint`, `test` e `build` terminam com exit 0 e sem `config_file_unsupported`.
2. `svelte.config.js` não existe mais e a configuração está integralmente no plugin `sveltekit()`.
3. `$lib` continua resolvendo (alias explícito), sem migração para `#lib`.
4. T007–T009 são marcadas `[X]` em `tasks.md` somente após a evidência real ser registrada acima.

## Notas

- Artefatos `release/` e `STATE.md` permanecem fora de escopo neste ciclo.
- Fonte da migração: guia oficial SvelteKit v3 (seções "Configuration" e "$lib is now #lib").
