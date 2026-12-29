# Axis 4 — Pre-setup discovery endpoint security constraints

Access date for all sources: 2026-12-28. Labels: `[EV]` verified in fetched source, `[NV]` not verified, `[INF]` inference.

## Question

What security constraints must a public, unauthenticated pre-setup discovery/configuration endpoint satisfy in a self-hosted app (one-time bootstrap), so it guides the operator without leaking secrets, enabling takeover, or trusting spoofable headers?

## Findings

### 1. The pre-setup window is itself the vulnerability class

- A public setup surface exists only because no credential can exist yet; real products still treat it as a first-writer-wins boundary. Home Assistant's onboarding is "deliberately unauthenticated", and an unauthenticated route in that window (backup upload) allowed root-level file writes during a fresh install; the disclosure warns not to leave the onboarding window reachable from an untrusted network and notes zeroconf makes an unfinished setup easy to find on a LAN. CVE-2026-64825, fixed in Core 2026.6.0+. [EV]
  - https://www.hkolla.dev/disclosures/cve-2026-64825-home-assistant-onboarding-backup-traversal
- Nginx-UI CVE-2026-42222 (GHSA-mxqh-q9h6-v8pq, published 2026-04-27, High, affected `= 2.3.5`, patched: none listed): `POST /api/install` accepted unauthenticated attacker-controlled bootstrap data during a 10-minute initial window, setting JWT secret, node secret, certificate email, and initial admin credentials. Advisory fixes: do not rely on a time window as a security boundary; require a local-only/out-of-band one-time bootstrap token generated at startup and stored locally; bind initial setup to loopback by default; remove pre-install unauthenticated exceptions from adjacent routes (`/api/self_check`, `/api/restore`); narrow CORS on setup endpoints so `/api/install` is not callable cross-origin. [EV]
  - https://github.com/advisories/GHSA-mxqh-q9h6-v8pq
- InvoicePlane GHSA-37pr-q48j-46gg (affected 1.7.1, patched none): setup controller gated only on `DISABLE_SETUP`, never on `SETUP_COMPLETED`, and wrote the config file before validating DB connectivity; an unauthenticated visitor could overwrite live DB settings. Recommended: check completion state, deny access after install, and add "a one-time lock file or explicit installation state verification". [EV]
  - https://github.com/InvoicePlane/InvoicePlane/security/advisories/GHSA-37pr-q48j-46gg
- MODX Revolution GHSA-29x3-p8jx-79m7 (published 2026-12-17, Critical, CVSS 9.8): unauthenticated setup wizard PHP code injection; "the wizard performs no authentication of its own". Fix guidance: remove `setup/` after installation, or block web access; verify `setup/.locked` exists; sites that completed installation and are locked are not exposed. [EV]
  - https://github.com/modxcms/revolution/security/advisories/GHSA-29x3-p8jx-79m7
- Xeams XEAMS-2026-002 (published 2026-11-26, Critical, fixed build 6477): an unauthenticated remote attacker could invoke the one-time initial setup wizard on a fully configured production server via a predictable operation token, resetting the admin password; "the setup wizard is intended to run only once". Vendor added reCAPTCHA to block script-based connections. [EV]
  - https://www.xeams.com/security-advisory-nov26-2026.htm
- OctoPrint GHSA-7rc7-c3pf-w87r (published 2026-11-16, Moderate, CWE-306/863, affected `<2.0.0`, patched `2.0.0`): an unauthenticated backup-restore upload stayed open "while the first-run wizard was still running" even after the admin had been created; fixed by ending unauthenticated restore as soon as the first admin is created. This is a race/window-closing failure, not a header bug. [EV]
  - https://github.com/OctoPrint/OctoPrint/security/advisories/GHSA-7rc7-c3pf-w87r
- ci4ms GHSA-8rh5-4mvx-xj7j (published 2026-04-07, High, affected `<=0.31.3.0`, patched `0.31.4.0`): the post-install guard depended on a volatile cache; on cache miss/DB outage it failed open and allowed unauthenticated `.env` overwrite. Fix: durable `installed.lock` written at successful completion. Therefore install-state checks must not rely on cache/TTL and must fail closed. [EV]
  - https://github.com/ci4-cms-erp/ci4ms/security/advisories/GHSA-8rh5-4mvx-xj7j

### 2. Discovery payload design: strict allowlist, no secrets

- Exposing object properties that should not be read is OWASP API3:2023 Broken Object Property Level Authorization (formerly Excessive Data Exposure); inspecting responses is enough to identify sensitive data. [EV]
  - https://owasp.org/API-Security/editions/2023/en/0xa3-broken-object-property-level-authorization/
- OWASP API8:2023 Security Misconfiguration lists missing cache-control directives, missing/improper CORS, stack traces/sensitive error messages, and unnecessary features as vulnerable conditions; recommends enforcing response schemas to stop exception traces and valuable information. [EV]
  - https://owasp.org/API-Security/editions/2023/en/0xa8-security-misconfiguration/
- OWASP REST Security Cheat Sheet: passwords, security tokens, and API keys must not appear in URLs (logged), must move in headers/body; error responses should not reveal internal information/stack traces. [EV]
  - https://cheatsheetseries.owasp.org/cheatsheets/REST_Security_Cheat_Sheet.html
- Applies here: a pre-setup discovery payload should be a closed allowlist of booleans and explicitly public, non-secret configuration (e.g. `setup_required`, product version, enabled auth modes); never DB DSN/credentials, JWT/encryption keys, SMTP/OIDC client secrets, internal hostnames/IPs, environment values, setup tokens, or raw error strings. `[INF]` from the three sources above.
- Host/Origin-derived values: do not return request-derived host/proto/URL as a trusted value or accept it as a setup input. OWASP WSTG-INJT-17 (Host Header Injection) documents Host and `X-Forwarded-Host` causing redirects, web cache poisoning, virtual-host access, and password-reset manipulation. [EV]
  - https://owasp.github.io/www-project-web-security-testing-guide/latest/4-Web_Application_Security_Testing/07-Injection/17-Host_Header_Injection
- MDN `Forwarded`: the header is optional and "may be added to, modified, or removed, by any of the proxy servers on the path"; by design it can carry client-supplied data unless a trusted proxy sets it. [EV]
  - https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Forwarded

### 3. Trusted-proxy handling for `X-Forwarded-Host` / `X-Forwarded-Proto`

- AzuraCast GHSA-gv7r-3mr9-h5x8 (published 2026-04-23, High, affected `<=0.23.5`, patched `>=0.23.6`): `ApplyXForwarded` trusted client-supplied `X-Forwarded-Host` with no trusted-proxy allowlist, poisoning password-reset URLs and enabling reset-token exfiltration, password reset, 2FA destruction, and account takeover. Fixes: apply forwarded headers only when the peer is a trusted proxy; generate security-sensitive absolute URLs from a configured `base_url`, not request host. [EV]
  - https://github.com/AzuraCast/AzuraCast/security/advisories/GHSA-gv7r-3mr9-h5x8
- Express `trust proxy` guidance: enabling it makes `req.hostname` derive from `X-Forwarded-Host` (client- or proxy-settable), `req.protocol` from `X-Forwarded-Proto`, and `req.ip` from `X-Forwarded-For`; it is only correct when the deployment topology behind known proxies is configured. [EV]
  - https://expressjs.com/en/guide/behind-proxies/
- Constraint for the setup endpoint: derive canonical origin exclusively from explicit server config (or a verified, configured public origin); only consume forwarding headers when the immediate peer matches the configured trusted-proxy topology/hop count; never let a forwarded/host header populate a redirect, cookie domain, link, CORS decision, or trust flag. This mirrors the repo's existing fail-closed default (`FLORA_APP__TRUSTED_PROXY_HOPS=0` means headers are never trusted, `flora-api/src/middleware/rate_limit.rs`). [EV local + INF]
  - Local reference: `flora-api/src/middleware/rate_limit.rs`, `flora-core/src/config/app.rs`

### 4. Cache, lock-after-setup, and one-time state

- `Cache-Control: no-store` is the OWASP-recommended directive so compliant private/shared caches do not store or reuse a response (RFC 9111); caveat: it does not control the application Cache API, so keep sensitive responses out of app-managed caches too. [EV]
  - https://cheatsheetseries.owasp.org/cheatsheets/HTTP_Headers_Cheat_Sheet.html
  - https://cheatsheetseries.owasp.org/cheatsheets/REST_Security_Cheat_Sheet.html
- OWASP API8:2023 Scenario #2 shows missing `Cache-Control` causing private responses to be cached; missing cache-control directives is itself listed as misconfiguration. Applies to the discovery/status response and every setup POST response. [EV]
- After completion, the installer must be retired server-side, not merely hidden in the UI: MODX says remove/block `setup/` and verify `.locked`; InvoicePlane recommends checking `SETUP_COMPLETED` plus a one-time lock file; ci4ms requires a durable lock not cache; Nginx-UI says do not trust a time window. Rejecting post-completion discovery/setup consistently (e.g. `410 Gone` or `404`, with `409 Conflict` on a concurrent second bootstrap attempt where the existing API already defines it) and never disclosing which check failed is an `[INF]` recommendation consistent with those sources. [EV + INF]
  - Local status: existing `GET /api/v1/bootstrap/status` returns only `{"available": bool}` with `Cache-Control: no-store`; `POST /api/v1/bootstrap` uses a PostgreSQL advisory transaction lock plus count and returns 409 on repeat (`flora-api/src/routes/bootstrap.rs`).
- Race safety: Nginx-UI, OctoPrint, and ci4ms all show the first-run boundary fails when there is a time window or check-then-act gap. A single transaction holding a PostgreSQL advisory lock (or equivalent unique constraint) around the state re-check and all writes is the local precedent (`flora-api/src/routes/bootstrap.rs`); PostgreSQL advisory locks are session-scoped shared-memory locks suited to serializing such operations, with care not to hold transactions open during user input. [EV]
  - https://www.postgresql.org/docs/current/explicit-locking.html
- Rate limiting: OWASP API4:2023 requires limits on how often clients can call an API within a timeframe, tuned per endpoint, and specifically throttling repeated operations (e.g. OTP/password recovery). OWASP Authentication Cheat Sheet covers login throttling/account lockout and CAPTCHA as defense-in-depth; OWASP REST sheet lists 429 Too Many Requests for rate-limit rejection. Xeams used CAPTCHA to block scripted setup access. [EV]
  - https://owasp.org/API-Security/editions/2023/en/0xa4-unrestricted-resource-consumption/
  - https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html
- Rate limiting is not an access boundary: Nginx-UI says a 10-minute window is not protection; OWASP DoS sheet provides resource/connection limits as complementary controls. [EV]
  - https://cheatsheetseries.owasp.org/cheatsheets/Denial_of_Service_Cheat_Sheet.html

### 5. Origin/CSRF checks and CORS when UI and API origins differ

- OWASP CSRF Cheat Sheet: for state-changing requests, verify `Origin` (or fallback `Referer`) matches the exact target origin; "missing headers and `Origin: null` are not evidence of a same-origin request"; reject unless another configured defense (CSRF token) succeeds. Simple form POSTs are sent without preflight and can reach any origin, so disallow simple content types or require JSON/custom headers/token for setup writes. Login forms can also be CSRF targets even when unauthenticated. [EV]
  - https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html
- OWASP CORS Cheat Sheet: CORS is not access control and does not prevent CSRF; only browsers enforce it and scripts can't change `Origin`, but "any other client can send whatever `Origin` it likes". Allowing origins must compare against a fixed allowlist of full origins (scheme, host, port) and echo only exact matches; never reflect arbitrary `Origin`, never match prefixes/suffixes/loose regex, never allow `null`, allow only HTTPS origins in production, and list only specific origins. Not sending CORS headers is the safe default; keep public unauthenticated endpoints separate from credentialed endpoints; `Access-Control-Allow-Origin: *` without credentials is only acceptable for truly public data. [EV]
  - https://cheatsheetseries.owasp.org/cheatsheets/CORS_Security_Cheat_Sheet.html
- Nginx-UI advisory specifically recommends narrowing CORS on setup endpoints so `POST /api/install` cannot be called cross-origin, and adding regression tests for "no cross-origin installation via browser preflight and JSON POST". [EV]
- Implication for the split dev topology (`:5173` UI, `:3000` API): the dev UI origin must be an explicit, environment-scoped exact entry in the CORS allowlist; it must never be reflected or wildcarded, and must not be present in the production allowlist. In production the UI is same-origin behind the proxy, so no CORS headers are needed (safe default); proxy must not forward arbitrary `Origin`/`Host` changes. The existing Flora layer already enforces exact origins, rejects `*`, and enables credentials only for those exact origins (`flora-api/src/middleware/cors.rs`). [EV + INF]
- Because any non-browser client can forge `Origin`, an Origin allowlist alone cannot protect an unauthenticated setup endpoint; the real gate must be one-time server-side state + (for remote setups) a local/out-of-band bootstrap secret or loopback binding as Nginx-UI recommends. [EV]
- Existing local CORS/trusted-proxy context: exact-origin allowlist with `allow_credentials(true)`, `Vary: Origin` derived by tower-http, no wildcard (`flora-api/src/middleware/cors.rs`); `FLORA_APP__TRUSTED_PROXY_HOPS` default 0 and production warning when 0 because rate limiting keys on the proxy peer (`flora-core/src/config/app.rs`). [EV local]

## Evidence against / tradeoffs

- **Loopback-only or bootstrap-token gating conflicts with remote self-hosted setup.** A Seed target administered over LAN or SSH-forwarded UI cannot rely purely on loopback; a one-time token printed to logs/console solves that but adds operator friction and token handling/expiry policy. Nginx-UI's advisory recommends loopback/out-of-band token; Home Assistant's LAN zeroconf model shows LAN exposure is the realistic deployment. `[EV + INF]`
- **Origin/CORS checks are defense-in-depth only.** OWASP says CORS is not server access control and CORS does not stop CSRF; non-browser clients set arbitrary `Origin`. Relying on `Origin` alone would repeat AzuraCast's class of mistake. [EV]
- **Strict `no-store` can defeat legitimate caching.** Discovery is tiny and dynamic (changes at first setup), so caching is undesirable anyway; but `no-store` does not cover application-managed caches (OWASP HTTP Headers sheet), so the server must also avoid mirroring setup state in the frontend Cache API. [EV + INF]
- **Removing detail from discovery may hurt operator UX.** OWASP API3/API8 and installer CVEs favor minimal payloads and generic errors; the wizard may need to show DB/OIDC configuration requirements, but those should come from client-side static form definitions/config, never from server-side secret values. `[INF]`
- **Rate limiting behind a reverse proxy is topology-sensitive.** With `trusted_proxy_hops=0`, all clients share the proxy peer key (over-limiting); setting hops incorrectly trusts spoofable `X-Forwarded-For` (bypass). OWASP recommends tuning limits per endpoint but gives no universal thresholds. `[EV + INF]`
- **Hiding post-setup (404/410) vs 409 semantics.** Existing API returns 409 on repeated bootstrap; hiding existence with 404/410 is security-preferred but changes client behavior and makes operator diagnostics less clear; both are acceptable if no setup data is returned. `[INF]`
- **A fully public discovery endpoint is still useful.** The login/pre-setup UI needs to know whether bootstrap is available; a boolean-only `available` response satisfies that with minimal exposure. The existing `GET /api/v1/bootstrap/status` already follows this pattern. `[INF]`

## Gaps & [NV]

- No fetched OWASP document prescribes a single named "pre-setup discovery endpoint" standard; constraints are synthesized from OWASP API/REST/CSRF/CORS/headers guidance plus vendor advisories. [NV]
- NVD pages are client-rendered and did not yield readable text; CVE details were taken from the GitHub advisories and researcher disclosure, not directly re-verified on NVD. [NV]
- RFC 9110 `410 Gone` semantics were not fetched; the 404/410 recommendation is `[INF]`.
- A Hono cache-middleware advisory surfaced in search results, but its URL/date were not captured; it is excluded from the source list and findings rely on OWASP sources instead. [NV]
- No live cross-origin/Origin test was executed against Flora's bootstrap endpoint in this axis; local statements are code-reading evidence only. [NV]
- Exact rate-limit thresholds, lockout windows, and token rotation policy for a setup endpoint are not specified by the fetched OWASP sources; vendor advisories only demonstrate the failure modes. [NV]
- Whether Flora's production canonical origin can be guaranteed from config (vs proxy headers) was not verified beyond existing `trusted_proxy_hops` default-0 behavior. [NV]

## Sources

Accessed 2026-12-28.

1. OWASP WSTG — Testing for Host Header Injection (WSTG-INJT-17): https://owasp.github.io/www-project-web-security-testing-guide/latest/4-Web_Application_Security_Testing/07-Injection/17-Host_Header_Injection
2. OWASP API Security Top 10 2023 — API3 Broken Object Property Level Authorization: https://owasp.org/API-Security/editions/2023/en/0xa3-broken-object-property-level-authorization/
3. OWASP API Security Top 10 2023 — API4 Unrestricted Resource Consumption: https://owasp.org/API-Security/editions/2023/en/0xa4-unrestricted-resource-consumption/
4. OWASP API Security Top 10 2023 — API8 Security Misconfiguration: https://owasp.org/API-Security/editions/2023/en/0xa8-security-misconfiguration/
5. OWASP Cheat Sheet — HTTP Headers: https://cheatsheetseries.owasp.org/cheatsheets/HTTP_Headers_Cheat_Sheet.html
6. OWASP Cheat Sheet — REST Security: https://cheatsheetseries.owasp.org/cheatsheets/REST_Security_Cheat_Sheet.html
7. OWASP Cheat Sheet — CSRF Prevention: https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html
8. OWASP Cheat Sheet — CORS Security: https://cheatsheetseries.owasp.org/cheatsheets/CORS_Security_Cheat_Sheet.html
9. OWASP Cheat Sheet — Authentication: https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html
10. OWASP Cheat Sheet — Denial of Service: https://cheatsheetseries.owasp.org/cheatsheets/Denial_of_Service_Cheat_Sheet.html
11. OWASP HTML5 Security Cheat Sheet: https://cheatsheetseries.owasp.org/cheatsheets/HTML5_Security_Cheat_Sheet.html
12. GitHub Advisory — Nginx-UI unauth first-boot claim, CVE-2026-42222, GHSA-mxqh-q9h6-v8pq (published 2026-04-27): https://github.com/advisories/GHSA-mxqh-q9h6-v8pq
13. GitHub Advisory — InvoicePlane Unauthenticated Setup Reconfiguration, GHSA-37pr-q48j-46gg: https://github.com/InvoicePlane/InvoicePlane/security/advisories/GHSA-37pr-q48j-46gg
14. GitHub Advisory — MODX Unauthenticated RCE in Setup, GHSA-29x3-p8jx-79m7 (published 2026-12-17): https://github.com/modxcms/revolution/security/advisories/GHSA-29x3-p8jx-79m7
15. Xeams Security Advisory XEAMS-2026-002, Unauthorized Access to Setup Wizard via Predictable Operation Token (published 2026-11-26): https://www.xeams.com/security-advisory-nov26-2026.htm
16. GitHub Advisory — OctoPrint setup wizard restore-window hijacking, GHSA-7rc7-c3pf-w87r (published 2026-11-16): https://github.com/OctoPrint/OctoPrint/security/advisories/GHSA-7rc7-c3pf-w87r
17. GitHub Advisory — ci4ms Post-Installation Re-entry via Cache-Dependent Install Guard Bypass, GHSA-8rh5-4mvx-xj7j (published 2026-04-07): https://github.com/ci4-cms-erp/ci4ms/security/advisories/GHSA-8rh5-4mvx-xj7j
18. Harish Kolla disclosure — CVE-2026-64825 Home Assistant onboarding backup traversal (GHSA-5hxg-r395-fqxx, fixed Core 2026.6.0+): https://www.hkolla.dev/disclosures/cve-2026-64825-home-assistant-onboarding-backup-traversal
19. GitHub Advisory — AzuraCast Password Reset Poisoning via Untrusted X-Forwarded-Host, GHSA-gv7r-3mr9-h5x8 (published 2026-04-23): https://github.com/AzuraCast/AzuraCast/security/advisories/GHSA-gv7r-3mr9-h5x8
20. Express — Behind proxies (`trust proxy`): https://expressjs.com/en/guide/behind-proxies/
21. MDN — `Forwarded` header: https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Forwarded
22. PostgreSQL Documentation — Explicit Locking, Advisory Locks: https://www.postgresql.org/docs/current/explicit-locking.html
23. Local code evidence (read-only): `flora-api/src/routes/bootstrap.rs`, `flora-api/src/middleware/cors.rs`, `flora-api/src/middleware/rate_limit.rs`, `flora-core/src/config/app.rs`.
