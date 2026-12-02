# Validação R4 — ciclo 142: Landing pública da Flora e separação do login (`/login`)

- **Status**: PASS local; `[NV]` CI remoto no head do PR, ACR pós-push e promoção `dev -> main`.
- **Comportamento final**: `/` serve a landing pública (marketing) sem autenticação; `/login` concentra bootstrap/senha/OIDC com retorno para `/`; guards, invalidação, logout e erros de callback apontam para `/login`; navegação e foco acessíveis em desktop e mobile.
- **Evidência**: `.specify/validations/142-landing-page/evidence.md` (tabela comando → saída), `captures/{landing-desktop,login,landing-mobile-menu,landing-mobile}.png` e `test-roadmap.md`.
- **Gates**: frontend `check` 0/0, `lint` limpo, Vitest `server` 25 arquivos / 111 testes, `build` ok; sonda em navegador real 12/12; axe WCAG 2.2 AA sem achados em `/`, nas 4 abas do painel de produto, `/login` e mobile.

## Agentic Code Review

- **Rodada 1** (`ACR142Landing`, contexto/provider independente) — `Verdict: correct`, sem blockers. Achado P3: as seções produzidas por `Reveal.svelte` ficam com `opacity-0` fora da viewport, então a auditoria axe original cobria só o acima da dobra (axe trata `opacity: 0` como oculto) e o material impresso perderia seções. **Corrigido**: `print:opacity-100 print:translate-y-0` no wrapper e sonda reexecutada após scroll completo (todos os reveals disparados) antes do axe; `main#conteudo` recebeu `tabindex="-1"` para transferência de foco do skip link em Safari/VoiceOver. A reexecução com as seções visíveis revelou ainda duas violações de contraste (`text-ink/60` 4.47:1 e `text-ink/40` 2.49:1), corrigidas para `text-ink/70` e reconfirmadas sem achados.
- **Advisories remanescentes (não bloqueantes, dono = próximo ciclo)**: “Voltar ao início” hardcoded em vez de i18n; copy da landing hardcoded pt-BR (não-objetivo declarado); `mailto:` sem destinatário (intencional, confirmar UX); constantes de link duplicadas em três componentes (extrair para `$lib/landing/links.ts`).

## Rollback

Reverter o merge do PR; sem migration, dados ou dependências novas.
