# Bug assessment — release SBOM invocation incompatible with pinned cargo-cyclonedx

- **Report**: first real tag (`v0.40.0`, pushed 2026-12-13 under SWE authorization) triggered `release.yml`; run 49166300434 FAILED at "Generate deterministic CycloneDX 1.5 JSON" with exit 2: `the argument '--describe <DESCRIBE>' cannot be used with '--override-filename <FILENAME>'` (cargo-cyclonedx 0.5.10, pinned since the pipeline was prepared in cycle 031 but never exercised until this tag).
- **Current**: pipeline cannot publish any release; no draft was created (failure precedes draft creation). The broken tag was deleted remotely after diagnosis (recreatable on the fixed `main`).
- **Expected**: tag push produces the deterministic SBOM, validates it, creates the draft, attaches assets, publishes, verifies — unchanged downstream steps.
- **Preserved**: single SBOM file at repo root (`flora-sbom.cdx.json`), CycloneDX 1.5, `--license-strict`, aarch64 target, tag-identity injection, schema validation, duplicate-file fail-closed guard, draft→publish flow.
