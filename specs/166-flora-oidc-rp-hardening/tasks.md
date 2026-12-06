# Tasks: 166 — Flora OIDC RP Hardening

- [x] T001 G1: migration UNIQUE `oidc_subject` + callback duplicate-insert recovery.
- [x] T002 G2: `sessions.id_token_hint` migration/model/repository; logout builds `end_session_url`; frontend follows it.
- [x] T003 G3: refresh rotation with new `jti`, `refresh_token_id` chain, old-session revocation.
- [x] T004 G4: typed discovery document; authorize/token/JWKS/end-session from discovery.
- [x] T005 G5: asymmetric ID-token algorithm allowlist.
- [x] T006 G6: HttpOnly state cookie set/verify/clear; CORS credentials; frontend `credentials: 'include'`.
- [x] T007 G7: documented password/bootstrap decision + `local_password_login_enabled` switch.
- [x] T008 Mock OP: end-session endpoint, discovery overrides, recorded requests.
- [x] T009 Tests: unit (discovery/alg/end-session), mock-OP integration (cookie, discovery), DB contract (rotation/logout/unique).
- [ ] T010 Gates: fmt, strict clippy, focused tests, DB auth leg, `check_gate_integrity.py`; record evidence.
