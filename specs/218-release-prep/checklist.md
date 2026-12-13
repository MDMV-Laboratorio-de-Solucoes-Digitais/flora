# Checklist — 218 release prep automático no merge em main

- [ ] Workflow dispara só em push para `main` + dispatch manual; `contents: read`, timeout ≤10m, concurrency sem cancel
- [ ] cog `7.0.0` via install-action SHA-pinado, checksum, sem fallback
- [ ] Derivação cobre os 3 casos (sem tag / tag == Cargo / tag < Cargo); nenhum push/tag/release no workflow
- [ ] Changelog do intervalo (`remote`) + stderr preservado como evidência no artefato
- [ ] `cog check -l -i` com tag; aviso explícito no bootstrap; workflow fora dos required checks
- [ ] `cog.toml` mínimo aceito pelo cog local
- [ ] Simulação local nos casos bootstrap e com-tag registrada (check com resultado observado)
- [ ] Validadores verdes (deploy, canaries, path-policy, oráculo 170); `release.yml` intocado
