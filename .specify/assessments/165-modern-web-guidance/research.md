# Research - 165

Fonte primária: assessment do HQ (`decision.md` go/ADAPT + `research.md`) — não duplicar a pesquisa, só o delta de implementação no flora:

- Skill `modern-web-guidance` de `GoogleChrome/modern-web-guidance`; **sem semver/tag/SHA upstream** — o pin evidenciado é o `skills-lock.json` gerado pelo `skills add` (v2, `computedHash`); restore via `skills experimental_install`. Versão CLI local observada no piloto: pacote `1.0.3`.
- Telemetria do MWG/`skills` ligada por omissão (`play.googleapis.com`); opt-out `DISABLE_TELEMETRY=1` + `DO_NOT_TRACK=1` antes de qualquer invocação.
- `legacy-scan` é local (offline após fetch do pacote); `@latest` rejeitado pela decisão — forma pinada `modern-web-guidance@1.0.3` (inferência marcada).
- Estado flora verificado: sem `.agents/`, sem `engines`/`browserslist`/`packageManager`, `npm ci` no Dockerfile de frontend vs Bun no CI (ambos os lockfiles), zero `color-scheme`.
