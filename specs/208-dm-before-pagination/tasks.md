# Tasks 208 — DM before pagination

- [ ] T001 `flora-core`: `list_messages_before_in_tx` em `dm_repository.rs`
- [ ] T002 `flora-api`: param `before`, validação/exclusividade e branch no handler `list_messages`
- [ ] T003 `flora-tests`: contrato `db_dm_before_pagination_walks_backwards` + pisos `dms` 24→25 (`rust.yml`, `check_gate_integrity.py`)
- [ ] T004 frontend api: `listDmMessages(..., before?)`
- [ ] T005 frontend utils: `prependDmMessages` + units (dedup, vazia, ordem)
- [ ] T006 frontend page: botão load-older, scroll preservado, estado `hasOlderMessages`; i18n `dms.loadOlder`
- [ ] T007 gates locais (fmt/clippy/test workspace/unit/build + leg dms em PG18) e evidência
- [ ] T008 capturas antes/depois headless + PR com tríade (CI verde no head, evidência, ACR)
