# Idea Intake: Coolify deploy overload

- **Slug**: 215-coolify-deploy-optimization
- **Created**: 2026-12-13
- **Source**: pasted text (operator, this session); no URL fetched — "Coolify" is the topic, not a source URL. URL Trust Policy: N/A (nothing fetched).
- **Type**: improvement
- **Cycle mode**: full assess funnel in one session, hard stop at decide (per triggering prompt §0). Fallback declaration: the referenced `PROMPT_INTAKE.md` (mdmv-dark-factory) was located but the full multi-branch intake procedure is applied via this repo's `.omp/commands/speckit.assess.intake.md` template + the triggering prompt's fallback mínimo; deep branches (media ladders E/N) are N/A because the source is a short text, not video/audio.

## Idea (as captured)

> Fonte: Deploy no Coolify
>
> Os deploys do Flora no Coolify estão sobrecarregando o servidor.
> O CI/CD está configurado para fazer build do zero no servidor do Coolify? Ou está pegando o que já foi buildado no github e apenas deployando, e mesmo assim está gargalando o servidor?
> Como podemos otimizar isso?

## Three voices

- **fonte**: the quoted block above, verbatim (operator's words, no secrets present).
- **operador**: the SWE operating the Flora server/Coolify instance, asking (a) where the build actually runs today and (b) how to optimize.
- **captura**: this assess session (orchestrator + research subagents). No external page was fetched; all evidence comes from this repository and the GitHub CLI/API.

## Restated

Flora deploys through Coolify appear to overload the server. It is unknown to the requester whether builds run from scratch on the Coolify host or whether pre-built artifacts from GitHub are merely deployed — and either way the host bottlenecks. The assessment must establish where build work happens today and shape optimization options.

## Origin & Context

- **Raised by**: operador (SWE), 2026-12-13, via the assess-full-cycle prompt.
- **Trigger**: observed server overload correlated with Flora deploys on Coolify `[NEEDS CLARIFICATION: NC-2 — which metric, when]`.
- **Known local context** (from tree, not from the source): four Coolify deploy workflows exist (`.github/workflows/docker-{staging,production-api,staging-web,frontend}.yml`), branch-guarded, fail-closed on missing webhooks, with an exact gate-proof step (`scripts/ci/check_deploy_workflows.py`); production runs on the same self-hosted stack the Seed profile targets (small VPS).

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — Coolify server specification and co-resident workloads (CPU/RAM/disk, other apps on the host)]
- [NEEDS CLARIFICATION: NC-2 — the observed overload signature (CPU/RAM/IO saturation, deploy duration p95, which workflows, when)]
- [NEEDS CLARIFICATION: NC-3 — current Coolify app configuration (build pack: Dockerfile vs Nixpacks vs prebuilt image; trigger: webhook vs polling) — lives outside this repo]
