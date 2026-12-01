# Test Roadmap — 137: Qualificação SpecKit Assess e Hardening UX/WCAG do Gerador de Senhas

1. `bun run check` (`svelte-check`)
2. `bun run lint` (`prettier --check` + `eslint`)
3. `bun run test:unit -- --run --project server` (`vitest`)
4. `bun run build` (`@sveltejs/adapter-node`)
5. `bun run test:e2e` (Playwright + `axe-core` WCAG 2.2 AA em 18 pontos)
