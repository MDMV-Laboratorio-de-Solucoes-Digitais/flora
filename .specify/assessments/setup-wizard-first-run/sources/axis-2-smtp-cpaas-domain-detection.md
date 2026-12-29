# Axis 2 — SMTP/CPaaS/domain detection feasibility

## Question

What can a self-hosted app realistically auto-detect or auto-suggest for email/SMTP/CPaaS and domains without adding heavy dependencies or violating privacy, and what should be honest operator guidance when detection is impossible?

Scope: Flora (`Rust/Axum` + SvelteKit, single-VPS "Seed" self-hosted target). Labels: `[EV]` verified in fetched source/command on 2026-12-28; `[NV]` unverified; `[INF]` inference. Research date 2026-12-28.

## Findings

### 1. MX lookup tells you the *mailbox* provider, not the *sending* provider

- An MX query on the email domain returns the inbound mail host. Google Workspace's documented MX value is now the single record `smtp.google.com`; legacy `aspmx` values remain supported for older domains. [EV] (Google Workspace, "Set up MX records")
- Microsoft 365's Exchange Online MX target is `<MX token>.mail.protection.outlook.com`. [EV] (Microsoft Learn, "External DNS records")
- Live check 2026-12-28: `gmail.com` MX → `gmail-smtp-in.l.google.com` (and alt1–4); `contoso.com` MX → `contoso-com.mail.protection.outlook.com`. [EV] (curl DoH + `dig`)
- A suffix-match table (e.g. `*.google.com`, `*.mail.protection.outlook.com`) is enough to suggest "your mailboxes appear to be at Google Workspace / Microsoft 365". No dependency needed; DoH JSON or local resolver suffices.
- **Why this is only a hint:** MX points at who receives mail. Transactional/CPaaS sending is usually configured on a *separate* sending subdomain, e.g. Resend defaults Return-Path to `send.example.com` and requires the operator to add DKIM/SPF (`TXT` + `MX` or `CNAME`) records generated in its dashboard. [EV] (Resend, "Add and verify a domain") Those records do not exist until the operator configures the provider, so the MX answer cannot reveal the CPaaS provider or credentials.
- `_submission._tcp` SRV records (RFC 6186) are a standards-track way to advertise an MSA (`SRV 0 1 587 mail.example.com`), but this is an MUA autoconfiguration mechanism and is rarely published for SaaS mailbox domains. [EV existence / NV real-world adoption] (RFC 6186)

### 2. What cannot be auto-detected (honest guidance)

- **CPaaS account/provider/credentials:** no DNS signal identifies which of Resend/Postmark/Mailgun/SES/SMTP2GO/Mailtrap the operator uses, nor whether a domain is verified there. The wizard must ask the operator (or offer presets), not infer.
- **Deliverability state:** SPF/DKIM/DMARC records can be *read back* by the server once a domain is known (`TXT <domain>`, `TXT _dmarc.<domain>`, `TXT <selector>._domainkey.<domain>`), because Resend publishes DMARC at `_dmarc` [EV] (Resend DMARC) and RFC 7489 uses `_dmarc.<domain>` TXT [EV] (RFC 7489 App. B.2.1). DKIM selector is provider-specific (Resend guide uses `resend._domainkey`) [EV] (Resend Hetzner guide). None of this tells you whether the *application* can send yet.
- **Outbound port reachability:** whether 25/465/587 are blocked by the VPS/ISP can only be learned by attempting a connection. Mailgun explicitly notes many ISPs block or throttle certain SMTP ports and offers 25/465/587/2525 for that reason. [EV] (Mailgun "Send via SMTP")
- **Existing SPF conflict:** Microsoft states a domain can only have a single SPF record, and multiple MX records can cause delivery problems. [EV] (Microsoft Learn) A wizard cannot merge or edit DNS automatically; it can only show the record the operator must add/merge.

### 3. Provider SMTP conventions (verified presets)

| Provider | Host | Ports / security | Auth convention | Label |
|---|---|---|---|---|
| Resend | `smtp.resend.com` | 25/587/2587 STARTTLS; 465/2465 implicit TLS | username `resend`, password = API key | [EV] Resend "Send with SMTP" |
| Postmark | `smtp.postmarkapp.com` (or `smtp-broadcasts.postmarkapp.com`) | 25, 2525, 587, STARTTLS (no 465 listed) | Server API token as both username and password | [EV] Postmark SMTP guide |
| Mailgun | `smtp.mailgun.org` | 25/587/2525 STARTTLS; 465 requires TLS | per-domain SMTP username/password | [EV] Mailgun "Send via SMTP" |
| SMTP2GO | `mail.smtp2go.com` | TLS on 25/2525/8025/587/80; SSL on 465/8465/443 | SMTP user + password | [EV] SMTP2GO "SMTP Relay" |
| Amazon SES | region-specific SMTP endpoint (`email-smtp.<region>…`, exact host [NV]) | STARTTLS 25/587/2587; TLS wrapper 465/2465 | SES SMTP credentials | [EV] ports (AWS "SMTP credentials"); host [NV] |
| Mailtrap | per-account host in dashboard (Global/EU regions; exact hostnames [NV]) | shown in Sending Setup | Host/Port/Username/Password copy-paste | [EV] Mailtrap SMTP integration |
| Brevo | not verified — docs fetch returned 403 | — | — | [NV] |

Takeaways for UI: no single default port works for every preset (Postmark documents only 25/2525/587; Resend/SES add 465 implicit TLS). A preset picker must store host + port + TLS mode (`starttls` vs `implicit_tls`), and the wizard should prefill 587 STARTTLS only as a neutral default.

### 4. DNS resolution options in this stack

- **Server-side native DNS (Rust crate):** `hickory-resolver` exposes `TokioResolver` / lookup APIs. [EV] (docs.rs index) It is not currently in `Cargo.lock`; adding it brings a DNS resolver dependency tree (`hickory-proto` etc.). [EV] (grep of `Cargo.lock` on 2026-12-28 returned nothing)
- **Existing manifest fact:** `lettre = "0.11"` is already listed in workspace `Cargo.toml` dependencies, but no crate references it and it is absent from `Cargo.lock` (unused today). [EV] (repo grep 2026-12-28) Whether `deny.toml` allows it under clippy/deny is [NV].
- **Server-side DoH (HTTPS JSON):** Cloudflare (`https://cloudflare-dns.com/dns-query`, `accept: application/dns-json`; also `one.one.one.one`) and Google (`https://dns.google/resolve?name=…&type=MX`) both answer JSON with `Status`, `Question`, `Answer` (type 15 = MX, 16 = TXT). [EV] (Cloudflare DoH docs; Google DoH JSON docs) Verified 2026-12-28: both returned HTTP 200 with `access-control-allow-origin: *` for an arbitrary `Origin`. [EV] (curl)
- **Browser-side vs server-side:** a browser has no native MX API; its only path is an HTTPS DoH fetch (both endpoints allow CORS today [EV curl]). But that sends the query from the operator's browser directly to a third party, requires widening CSP `connect-src`, and fails on air-gapped/offline deployments. A server-side call keeps CSP unchanged and lets an on-prem deployment use the local resolver. [INF]
- **Privacy cost of external DoH:** Cloudflare's privacy doc says it retains the source IP only as truncated/anonymized data up to 25 hours, and shares query names/query types with APNIC (not client IPs). [EV] (Cloudflare Public DNS Resolver privacy) Querying the operator's domain via Cloudflare/Google still discloses that domain name and timing to a third party. [INF]
- Recommendation: default to the deployment's own resolver (UDP 53) or direct DoH only when explicitly enabled; never make DNS lookup a blocking dependency of saving SMTP settings. [INF]

### 5. "Test SMTP settings" button

- Distinguish three levels: (a) connect + TLS handshake + EHLO, (b) authenticate, (c) send a test message. `lettre`'s `SmtpTransport::test_connection()` is documented as a NOOP test and closes the connection — it does **not** prove the username/password is valid. [EV] (docs.rs lettre) So auth must be exercised explicitly (or a real send to the operator's own address).
- Postmark warns its SMTP endpoint accepts all messages and logs bounces for errors, unlike its REST API which returns immediate error codes. [EV] (Postmark SMTP guide) So a green "test sent" can still hide an eventual bounce; the UI should say so. [INF]
- Useful diagnostic categories to return (sanitized, per Flora error convention): DNS resolution failed, TCP connect refused/timeout (possible port block), TLS handshake failed, authentication failed (535-class), sender/domain not verified. [INF]
- Guardrails: server-side test is an SSRF-shaped primitive (arbitrary host/port from an admin form); restrict to org admin, refuse private/link-local targets by default or require an explicit "internal relay" opt-in, set short timeouts, no automatic retries. [INF]
- Port fallback: try configured port; offer "try 587 STARTTLS then 465 implicit TLS" only on explicit click, and report which succeeded; never loop silently. [INF]

### 6. Guiding SPF/DKIM/DMARC setup with copy-paste values

- Show provider-generated records as a table (Type / Name / Value) with copy buttons and a zone-file snippet; Resend says records "must match exactly" and tells users to copy-paste. [EV] (Resend add-a-domain) Also surface the CNAME caveat: do not enable Cloudflare proxying (orange cloud) on DKIM CNAMEs or verification fails. [EV] (Resend add-a-domain)
- SPF: one TXT record per domain; Google Workspace documents `v=spf1 include:_spf.google.com ~all` for Workspace-only senders. [EV] (Google Workspace SPF; Microsoft Learn single-SPF rule)
- DMARC: TXT at `_dmarc`; `p` values `none` (no action), `quarantine`, `reject`; `rua=mailto:…` for aggregate reports; monitoring record example `v=DMARC1; p=none; rua=mailto:dmarc-feedback@example.com`. [EV] (RFC 7489 §6.3, App. B.2.1) Resend frames the same three policies and notes an email must pass either SPF or DKIM to be DMARC-compliant. [EV] (Resend DMARC; Resend policy table)
- Suggested honest sequence: verify SPF+DKIM first, publish DMARC `p=none` to monitor, then move to `quarantine`/`reject` once reports are clean. [INF, aligned with RFC 7489 + Resend docs]
- Add a "Recheck DNS" button that re-queries and shows current TXT/MX/CNAME values with TTL; never claim "live" instantly because of resolver caching. [INF]
- Never attempt automatic DNS writes (no registrar/provider API in scope); output copy-paste records only. [INF]

## Evidence against / risks (privacy, security, reliability)

- **Privacy:** external DoH leaks operator domain queries to a third party; Cloudflare's policy allows sharing query names (not IPs) with APNIC. [EV] Self-hosted/on-prem deployments may have no egress; any DoH call must be opt-in and degrade gracefully. [INF]
- **SSRF / network probing:** a server-side SMTP test can be pointed at internal hosts, databases, or cloud metadata IPs via host/port fields; needs admin-only gate, private-IP refusal by default, short timeout, and logging that excludes passwords. [INF]
- **Credential exposure:** SMTP passwords/API keys posted from browser to API must travel over TLS, be masked in UI, never logged or returned in diagnostics. [INF]
- **Reliability / false negatives:** port 25 and sometimes other SMTP ports are blocked by VPS/ISPs [EV Mailgun], so a failed test may be a network block, not wrong credentials; the message must say so. [INF]
- **False provider attribution:** MX suffix matching misclassifies domains behind mail gateways/vanity MX, and Google's MX value changed from `aspmx` to `smtp.google.com` for new setups. [EV Google] Phrase results as "appears to be …" and allow manual override. [INF]
- **SMTP success ≠ delivery:** Postmark's SMTP endpoint accepts all messages and logs bounces later. [EV] Test messaging should not promise inbox delivery.
- **Preset drift:** provider ports/regions change (Mailtrap Global vs EU; Mailgun EU host [NV]); presets are editable hints, not hard validation. [INF]

## Gaps & [NV]

- Brevo primary docs blocked (403); SMTP host/ports not verified. [NV]
- Amazon SES exact SMTP endpoint hostname not in the fetched page (only STARTTLS 25/587/2587 and TLS wrapper 465/2465 verified). [NV]
- Mailtrap concrete hostnames (e.g. sandbox/live hosts) not present in fetched snippets; only "dashboard credentials, Global/EU". [NV]
- Mailgun EU host `smtp.eu.mailgun.org` seen only in secondary web-search results, not a fetched Mailgun page. [NV]
- Whether Postmark accepts port 465 at all (its docs list 25/2525/587 only). [NV]
- `hickory-resolver` version/features and `lettre` 0.11 license compatibility with `deny.toml` not checked. [NV]
- No primary UX source found for "test SMTP settings" patterns beyond the lettre API and provider docs; UI guidance above is [INF].
- Provider MX-suffix table beyond Google/Microsoft is from secondary lookup-tool pages, not primary provider docs. [NV]
- Actual egress policy of a Seed-class deployment (DNS UDP 53 vs DoH vs blocked) not tested. [NV]

## Sources

All accessed 2026-12-28.

1. Google Workspace — Set up MX records for Google Workspace: https://knowledge.workspace.google.com/admin/domains/set-up-mx-records-for-google-workspace [EV]
2. Microsoft Learn — External domain name system records for Microsoft 365: https://learn.microsoft.com/en-us/microsoft-365/networking/external-domain-name-system-records?view=o365-worldwide [EV]
3. Resend — Add and verify a domain: https://resend.com/docs/dashboard/domains/add-a-domain.md [EV]
4. Resend — Send emails with SMTP: https://resend.com/docs/send-with-smtp [EV]
5. Resend — Implementing DMARC: https://resend.com/docs/dashboard/domains/dmarc [EV]
6. Resend — Hetzner DNS guide (DKIM selector `resend._domainkey`): https://resend.com/docs/guides/dns/hetzner [EV]
7. Postmark — Send email with SMTP: https://postmarkapp.com/developer/user-guide/send-email-with-smtp [EV]
8. Mailgun — Send via SMTP: https://documentation.mailgun.com/docs/mailgun/user-manual/sending-messages/send-smtp [EV]
9. SMTP2GO — SMTP Relay: https://developers.smtp2go.com/docs/smtp-relay [EV]
10. AWS — Amazon SES SMTP credentials (ports, STARTTLS, TLS wrapper): https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html [EV]
11. Mailtrap — Live Sending SMTP integration: https://docs.mailtrap.io/email-live-sending/setup/smtp-integration [EV]
12. Cloudflare — DNS over HTTPS (1.1.1.1): https://developers.cloudflare.com/1.1.1.1/encryption/dns-over-https/ [EV]
13. Cloudflare — DoH API requests (JSON, `application/dns-json`): https://developers.cloudflare.com/1.1.1.1/encryption/dns-over-https/make-api-requests/ [EV]
14. Cloudflare — Public DNS Resolver privacy: https://developers.cloudflare.com/1.1.1.1/privacy/public-dns-resolver/ [EV]
15. Cloudflare — Email records (SPF/DKIM/DMARC definitions): https://developers.cloudflare.com/dns/manage-dns-records/how-to/email-records/ [EV]
16. Google Public DNS — JSON API for DoH: https://developers.google.com/speed/public-dns/docs/doh/json [EV]
17. RFC 7489 — DMARC: https://www.rfc-editor.org/rfc/rfc7489.html [EV]
18. RFC 7208 — SPF: https://www.rfc-editor.org/rfc/rfc7208.html [EV, existence]
19. RFC 6186 — SRV records for email submission/access: https://datatracker.ietf.org/doc/html/rfc6186 [EV]
20. Google Workspace — Set up SPF: https://knowledge.workspace.google.com/admin/security/set-up-spf [EV]
21. hickory-resolver docs: https://docs.rs/hickory-resolver/latest/hickory_resolver/ [EV]
22. lettre `SmtpTransport` docs (`test_connection` NOOP): https://docs.rs/lettre/latest/lettre/transport/smtp/struct.SmtpTransport.html [EV]
23. Live commands 2026-12-28: `dig +short MX gmail.com`, `dig +short MX outlook.com`, `dig +short TXT _dmarc.google.com`; curl DoH JSON to `cloudflare-dns.com/dns-query` and `dns.google/resolve` (HTTP 200, `access-control-allow-origin: *`); repo greps for `lettre` and `hickory-resolver`. [EV]
