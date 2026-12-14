# Release record — 225 landing host-split

## Changelog
- Same web build now decides the root route by host: on the public host `flora.mdmv.com.br` the root serves the marketing landing (CTAs "Entrar" point at the absolute internal login `https://flora.mdmv.qzz.io/login`); on internal work hosts (`*.mdmv.qzz.io`) the root redirects (302) to `/login`. Every other path (`/login`, `/callback`, app routes, assets) is byte-identical on any host; localhost/preview still serve the landing at `/`.
- Deploy runbook documents adding `flora.mdmv.com.br` as a second domain on the production web app (DNS + panel are operator acts).

## SemVer
Behavior change at the root route only, no API/schema change → **PATCH** proposed at tag time. No version bump in this PR.

## Rollback
Revert the PR: the root serves the landing on every host again. Removing the extra domain in the Coolify panel alone also retires the public landing address.

## Communication
Operator-facing: after this reaches production, point the flora.mdmv.com.br DNS at the Coolify host and add the domain to the Flora Web app; until then the code is inert on the public name (it does not resolve) and the internal root redirect is the only live effect — login continues at `https://flora.mdmv.qzz.io/login` followed automatically from `/`.
