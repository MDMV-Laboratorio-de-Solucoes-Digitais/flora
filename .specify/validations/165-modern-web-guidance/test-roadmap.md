# Test roadmap - 165 modern-web-guidance

Superfícies: repo (skill pinada/lockfile), frontend (config + color-scheme), CLI (legacy-scan). Sem mudança de UI além do `color-scheme` (metadado de primeira pintura).
Pré-condições: rede para o fetch inicial do pin (telemetria off antes), PG host :5432 para o seed-flow, porta 3100 livre. Rollback: reverter merge.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | Restore do lockfile em cópia limpa da worktree (`skills experimental_install` ou conferência de hash) | `.agents/skills/modern-web-guidance/SKILL.md` presente, hash = lockfile | sim |
| S2 | `bun run check && bun run lint && bun run test:unit -- --run --project server` | exit 0 | sim |
| S3 | `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1 npx -y modern-web-guidance@1.0.3 legacy-scan apps/frontend --json` | JSON de triagem; achados disposicionados no evidence (0 não-triados no escopo) | sim |
| S4 | seed-flow local porta 3100 (envs do ciclo 164) | PASS incl. audits dark/light com color-scheme | sim |
| S5 | CI remota do PR (required + e2e) no head exato | SUCCESS observados via `gh` | sim |

Evidência por passo em `evidence.md`.
