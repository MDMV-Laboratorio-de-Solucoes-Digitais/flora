# Feature Specification: Modern Web Guidance pinado no Flora

**Feature Branch**: `feature/165-modern-web-guidance`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Delegação INBOX (decisão HQ `go`/`ADAPT`): pin por repo + telemetria off + política Baseline + correção `color-scheme`.

## User Scenarios & Testing

### User Story 1 - Skill MWG pinada por repositório (Priority: P1)

Como agente no flora, quero a skill `modern-web-guidance` instalada em `.agents/skills` com `skills-lock.json` commitado, para que a orientação web seja a mesma em qualquer máquina/sessão — sem versão flutuante nem telemetria.

**Independent Test**: `ls .agents/skills/modern-web-guidance` + lockfile presente; `skills experimental_install` restaura a partir do lockfile em checkout limpo.

**Acceptance Scenarios**:

1. **Given** clone limpo, **When** restaura pelo lockfile, **Then** `.agents/skills/modern-web-guidance/SKILL.md` existe com o mesmo `computedHash`.
2. **Given** invocações de `skills`/`modern-web-guidance` em dev/CI, **When** rodam, **Then** telemetria está desligada por env documentado (`DISABLE_TELEMETRY=1`, `DO_NOT_TRACK=1`).

### User Story 2 - Piso de browsers declarado (Priority: P2)

Como mantenedora do frontend, quero `engines.node` e `browserslist` declarados (Baseline widely available como piso; Baseline 2024 só para melhorias com `@supports`), para que Vite/esbuild e revisores saibam o alvo sem adivinhar.

**Acceptance Scenarios**:

1. **Given** `apps/frontend/package.json`, **When** lido, **Then** `engines.node` e `browserslist` declaram o piso e o `AGENTS.md` de frontend documenta os dois níveis + o PM por ambiente (Bun CI/dev, `npm ci` Docker).

### User Story 3 - UI nativa sincroniza com o tema (Priority: P3)

Como usuário em modo escuro, quero que scrollbars/controles nativos acompanhem o tema desde o primeiro paint, sem flash claro.

**Acceptance Scenarios**:

1. **Given** `flora.theme=dark` no storage, **When** a página carrega, **Then** `color-scheme: dark` está ativo (meta + CSS) junto da classe `.dark`.
2. **Given** tema claro, **When** carrega, **Then** `color-scheme: light`.

## Requirements

### Functional Requirements

- **FR-001**: `.agents/skills/modern-web-guidance` + `skills-lock.json` MUST estar commitados (pin por `computedHash`; sem `@latest` em nenhum comando documentado).
- **FR-002**: Telemetria (`DISABLE_TELEMETRY=1`, `DO_NOT_TRACK=1`) MUST estar documentada para dev/CI no `AGENTS.md` de frontend e aplicada no job de CI do frontend quando o arquivo não estiver em disputa com sessões ativas.
- **FR-003**: `apps/frontend/package.json` MUST declarar `engines.node` e `browserslist`; o alvo em dois níveis MUST estar no `AGENTS.md` de frontend.
- **FR-004**: A inconsistência de PM MUST estar resolvida ou documentada (Bun no CI/dev; `npm ci` no Dockerfile com `package-lock.json` sincronizado a partir do `bun.lock`).
- **FR-005**: `app.html` MUST ter `<meta name="color-scheme">` e o CSS MUST declarar `color-scheme` para light/dark sincronizado com `.dark`.
- **FR-006**: O `legacy-scan` pinado (`modern-web-guidance@1.0.3`) MUST ser reexecutado sobre `apps/frontend/` com achados triados no evidence (triagem, não gate); a limitação em `:global()` MUST estar documentada.
- **FR-007**: Gates existentes (check/lint/unit/e2e + axe WCAG 2.2 AA) MUST seguir verdes; nenhum gate afrouxado.

### Non-goals

Gate de CI com legacy-scan, tradução do corpus, polyfills legacy, vendoring além da skill pinada, mexer no `AGENTS.md` raiz ou em `rust.yml` (sessões ativas).

## Success Criteria

- **SC-001**: Restore do lockfile reproduz a skill em checkout limpo.
- **SC-002**: `color-scheme` computado casa com o tema nos dois modos (seed-flow verde).
- **SC-003**: Scan reexecutado com zero achados não triados; gates verdes locais + CI remota.
