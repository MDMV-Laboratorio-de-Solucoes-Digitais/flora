# Release — 142: Landing pública da Flora e separação do login (`/login`)

**Data**: 2026-12-02 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.25.2 → 0.26.0` — MINOR na linha documental de releases. Adiciona uma superfície pública nova (`/` marketing) e muda a rota de entrada da autenticação de `/` para `/login` (mudança de URL, sem mudança de contrato HTTP/API). Sem migrations, sem dependências novas.

## Changelog

- `T001` (herdado): landing pública em `/` com hero, prévia do produto, recursos, arquitetura, planos, open source, CTA e rodapé; navegação com menu móvel, skip link e âncoras; tipografia/cor próprias da landing em `layout.css`.
- `T002` (herdado): login movido para `/login`; guard do shell, invalidação de sessão, `logout` e erros de callback apontam para `/login`; link “Voltar ao início”.
- `T003` (consolidação): merge com `dev@b6aace9854`, gates frontend verdes, sonda de navegador 12/12 com capturas e auditoria axe sem achados; artefatos R4/R7.

## Evidência de aceite

Ver `.specify/validations/142-landing-page/evidence.md` e `validate.md`.

## Rollback

Reverter o merge do PR de promoção em `main` (ou redeployar a imagem/tag anterior de `main`) e redeployar; o deploy web de produção só ocorre em push para `main`, então reverter em `dev` não afeta produção. Sem migrations, dados ou dependências. A URL `/` volta a servir o login e `/login` deixa de existir.
