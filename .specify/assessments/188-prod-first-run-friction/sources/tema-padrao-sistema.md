# Source eixo: tema-padrao-sistema

- **Pergunta**: qual tema um usuário sem preferência salva recebe hoje, e onde `prefers-color-scheme` é honrado ou ignorado?
- **Responsável**: subagente explore `ses_da496c477ffeAQDh7k9sCaL7KX`; verificação do orquestrador por leitura direta dos arquivos citados.
- **Selos**: `[EV]` = lido no código em 2026-12-09 (HEAD `2b5eb8d85`).

## Achados (verificados)

- `[EV]` Sem valor salvo, nenhum `.dark` é adicionado: `apps/frontend/src/app.html:15-19` só adiciona a classe quando `localStorage['flora.theme'] === 'dark'`.
- `[EV]` Nenhum `prefers-color-scheme`/`matchMedia` de tema em `app.html:15-23`; busca no eixo achou apenas reduced-motion em `Reveal.svelte:21`.
- `[EV]` Tipo é só `'light' | 'dark'` (`apps/frontend/src/lib/utils/theme.ts:1`); `parseThemePreference` rejeita `'system'` (`theme.ts:48-53`).
- `[EV]` Cadeia de resolução termina em claro: salvo → classe `.dark` no root → `'light'` (`theme.ts:55-71`); sem consulta ao SO em nenhum passo.
- `[EV]` Store inicia em `'light'` (`apps/frontend/src/lib/state/ThemeStore.svelte.ts:10`; caminho corrigido pelo orquestrador — subagente citou `stores/`, inexistente) e sincroniza só via `ThemeSelector` em `/settings`.
- `[EV]` Seletor oferece apenas Claro/Escuro, sem opção sistema (`ThemeSelector.svelte:20-37`), com `aria-pressed` e status `aria-live`.
- `[EV]` `<meta name="color-scheme" content="light dark">` (`app.html:7`) declara suporte, não seleção; o CSS `:root` sem `.dark` é claro.

## Destino da NC

- NC-1 (`intake.md`): **respondida com fonte** — o claro-na-primeira-abertura é o contrato implementado da spec 121 (FR-001: salvo → `.dark` → `'light'`), não um defeito de regressão; a preferência do sistema nunca foi implementada (121 excluiu o modo `system` do escopo — ver `121-settings-theme-selector/define.md` via eixo prior-art).

## Lacunas

- `[NV]` Nenhuma execução em navegador real nesta fase; resultado visual inferido do caminho de código `[INF]`.
- `[NV]` Componentes de landing/marketing com cores hardcoded independentes da classe root não auditados neste eixo.
