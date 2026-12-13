# Converge 222 — purge↔DB consistency (append-only)

- Remoção fiel ao spec: −91 linhas em 3 arquivos, zero adições de comportamento; DELETE vivo (`soft_delete_file_in_tx` → commit → `delete_stored_file`) byte-intocado.
- Ajuste pós-clippy: import `chrono::{Duration, Utc}` removido do service (ficou sem uso após a remoção do purge).
- O resíduo "purge↔DB" do item 5 da checklist SEED fecha pela remoção: não existe mais caminho público capaz de orphanar blobs, apagar blob antes do UPDATE, ou restaurar metadado sem bytes. O futuro janitor de retenção, quando houver consumidor, nasce FORCE-safe com captura de paths (desenho registrado no assess).
- Pendente: CI remoto no head exato + ACR (tríade).
