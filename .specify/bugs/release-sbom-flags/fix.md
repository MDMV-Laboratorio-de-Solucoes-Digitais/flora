# Fix — release SBOM invocation

Change in `.github/workflows/release.yml` (Generate step only):
- Generate from `flora-api/Cargo.toml` (the shipped binary crate; its dependency tree includes the workspace libraries flora-core/flora-messaging/flora-search) without `--describe` (the 0.5.10 default for a single manifest is the single-BOM "crate" mode; explicitly passing `--describe crate` conflicts with `--override-filename`).
- Move the emitted `flora-api/flora-sbom.cdx.json.json` to the workspace root as `flora-sbom.cdx.json` (the tool appends `.json` to the override name and writes next to the manifest).
- Delete the per-member stray copies the tool also emits across the workspace, then keep the existing fail-closed duplicate guard and all downstream steps byte-identical.

Preserved: SBOM filename at root, CycloneDX 1.5, `--license-strict`, aarch64 target, identity injection, schema validation, draft→attach→publish→verify.
