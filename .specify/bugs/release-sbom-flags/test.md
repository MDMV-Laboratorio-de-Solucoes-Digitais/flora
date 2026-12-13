# Test — release SBOM invocation fix (2026-12-13)

Tool: cargo-cyclonedx 0.5.10 installed locally (`cargo install --locked`), same pin as CI.

| Step | Observed | Result |
|---|---|---|
| Original invocation (`--describe crate --override-filename`) | `error: the argument '--describe <DESCRIBE>' cannot be used with '--override-filename <FILENAME>'` (also the CI run 49166300434 failure) | reproduced |
| Workspace root + override, no describe | per-member files `flora-sbom.cdx.json.json` ×6 — duplicate-guard territory | rejected |
| Fixed invocation (flora-api manifest, no describe, override, mv, stray cleanup) | single root `flora-sbom.cdx.json`; duplicate guard passes; `metadata.component` = `flora-api 0.40.0`; 337 components incl. flora-core/flora-messaging/flora-search; sha256 recorded in cycle evidence | PASS |
| Validators | `check_deploy_workflows.py` PASS; canaries self-test PASS; YAML parses | PASS |

Live proof pending: the next tag run on the fixed `main` (promotion of this fix by the SWE, then re-tag `v0.40.0`; the failed tag was deleted remotely and no release/draft was ever created).
