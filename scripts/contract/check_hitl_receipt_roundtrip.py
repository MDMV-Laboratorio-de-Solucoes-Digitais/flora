#!/usr/bin/env python3
"""Round-trip HITL D15: recibo emitido pela Flora x validadores da MDMV-Autonoma.

Fixture derivada das constantes do vetor dourado do emissor Flora
(`flora-api/src/adapters/hitl_receipt.rs`, teste
`test_canonical_payload_and_signature_match_python_vector`) — nenhuma copia
manual: se o Rust renomear as constantes, este harness falha alto.
Os validadores da Autonoma sao importados somente-leitura da arvore irma
(`MDMV-Autonoma/src/contracts/`); nenhuma credencial real e usada — o segredo
e o vetor publico de teste que vive no codigo-fonte da Flora.

Mutaçoes que miram checks posteriores (metrics/producer/status) sao
re-assinadas com o segredo de teste: sem re-assinatura elas cairiam em
`invalid_signature` antes do gate exercitado. A mutacao RT-003 NAO e
re-assinada exatamente para provar esse gate.

Uso:
    python3 scripts/contract/check_hitl_receipt_roundtrip.py [--self-test]
    AUTONOMA_ROOT=/caminho/MDMV-Autonoma python3 ... (default: irmao do repo)

Exit: 0 = todos os cenarios PASS; 1 = algum FAIL; 2 = Autonoma nao encontrada.
"""

from __future__ import annotations

import argparse
import copy
import hashlib
import hmac
import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
ADAPTER_RS = REPO_ROOT / "flora-api" / "src" / "adapters" / "hitl_receipt.rs"


def load_flora_vector() -> tuple[str, str, str, dict]:
    """Extrai SECRET/SIGNATURE/CANONICAL do fonte Rust do emissor Flora."""
    text = ADAPTER_RS.read_text(encoding="utf-8")

    def literal(name: str) -> str:
        match = re.search(rf'const {name}: &str = ("(?:\\.|[^"\\])*");', text)
        if not match:
            raise AssertionError(f"constante {name} nao encontrada em {ADAPTER_RS}")
        return json.loads(match.group(1))

    secret = literal("SECRET")
    signature = literal("SIGNATURE")
    canonical = literal("CANONICAL")
    unsigned = json.loads(canonical)
    return secret, signature, canonical, unsigned


def canonical_bytes(payload: dict) -> bytes:
    return json.dumps(
        payload, sort_keys=True, separators=(",", ":"), ensure_ascii=False
    ).encode("utf-8")


def sign(unsigned: dict, secret: str) -> str:
    return hmac.new(
        secret.encode("utf-8"), canonical_bytes(unsigned), hashlib.sha256
    ).hexdigest()


def resigned(fixture: dict, secret: str) -> dict:
    """Re-assina uma copia mutada (exercita gates posteriores ao HMAC)."""
    mutated = copy.deepcopy(fixture)
    unsigned = {k: v for k, v in mutated.items() if k != "signature_hmac"}
    mutated["signature_hmac"] = sign(unsigned, secret)
    return mutated


def load_autonoma():
    import os

    env_root = os.environ.get("AUTONOMA_ROOT")
    if env_root and not (Path(env_root) / "src" / "contracts" / "flora_bridge.py").exists():
        return None  # raiz explicita invalida: falha alto, sem fallback silencioso
    candidates = [Path(env_root)] if env_root else []
    # Sobe a partir do repo (checkout principal ou worktree aninhada) ate a
    # raiz MDMV, onde fica a arvore irma MDMV-Autonoma.
    candidates += [anc / "MDMV-Autonoma" for anc in REPO_ROOT.parents]
    root = next(
        (
            c
            for c in candidates
            if (c / "src" / "contracts" / "flora_bridge.py").exists()
        ),
        None,
    )
    if root is None:
        return None
    sys.dont_write_bytecode = True  # import somente-leitura: sem tocar a arvore irma
    sys.path.insert(0, str(root))
    from src.contracts.delegation_contract import verify_verification_receipt
    from src.contracts.flora_bridge import ingest_flora_hitl_receipt

    return verify_verification_receipt, ingest_flora_hitl_receipt


def evaluate(fixture: dict, secret: str, verify, ingest, canonical: str,
             signature: str) -> list[tuple[str, bool, str]]:
    results: list[tuple[str, bool, str]] = []

    def check(sid: str, ok: bool, detail: str) -> None:
        results.append((sid, ok, detail))

    # RT-002 (parcial aqui): canonicalizacao + HMAC cruzado em stdlib.
    unsigned = {k: v for k, v in fixture.items() if k != "signature_hmac"}
    rt002 = (
        canonical_bytes(unsigned).decode("utf-8") == canonical
        and sign(unsigned, secret) == signature
        and len(unsigned) == 7
    )
    check("RT-002", rt002, "canonical bytes == vetor Rust; HMAC recomputado == SIGNATURE")

    # RT-001: caminho feliz verify + ingest.
    v = verify(fixture, secret=secret)
    i = ingest(fixture, secret=secret)
    check(
        "RT-001",
        v.get("valid") is True
        and v.get("reason") == "verified"
        and i.get("valid") is True
        and i.get("approved") is True
        and i.get("reason") == "verified_flora_hitl_decision",
        f"verify=({v.get('valid')},{v.get('reason')}) ingest=({i.get('valid')},{i.get('approved')},{i.get('reason')})",
    )

    # RT-003: mutacao SEM re-assinar -> invalid_signature.
    bad = copy.deepcopy(fixture)
    bad["artifacts_hash"] = ("b" if bad["artifacts_hash"][0] != "b" else "c") + bad[
        "artifacts_hash"
    ][1:]
    v = verify(bad, secret=secret)
    i = ingest(bad, secret=secret)
    check(
        "RT-003",
        v.get("valid") is False
        and v.get("reason") == "invalid_signature"
        and i.get("approved") is False,
        f"reason={v.get('reason')}",
    )

    def resigned_case(sid: str, mutate, expect_ingest_reason: str | None,
                      expect_verify_reason: str | None = None) -> None:
        mutated = copy.deepcopy(fixture)
        mutate(mutated)
        mutated = resigned(mutated, secret)
        v = verify(mutated, secret=secret)
        i = ingest(mutated, secret=secret)
        if expect_verify_reason is not None:
            ok = v.get("valid") is False and v.get("reason") == expect_verify_reason
            detail = f"verify=({v.get('valid')},{v.get('reason')})"
        else:
            ok = i.get("reason") == expect_ingest_reason and i.get("approved") is False
            detail = f"ingest=({i.get('valid')},{i.get('approved')},{i.get('reason')})"
        check(sid, ok, detail)

    resigned_case(
        "RT-004a",
        lambda m: m["metrics_payload"].update(next_stage="s7_billing"),
        "invalid_next_stage",
    )
    # RT-004b: hardening da Autonoma (PRs #429/#431) removeu o .lower() —
    # caixa alta em next_stage agora e rejeitada no ingest (D15 test.md).
    mut = copy.deepcopy(fixture)
    mut["metrics_payload"]["next_stage"] = "S4_MONETIZATION"
    mut = resigned(mut, secret)
    i = ingest(mut, secret=secret)
    check(
        "RT-004b",
        i.get("valid") is False
        and i.get("approved") is False
        and i.get("reason") == "invalid_next_stage",
        f"ingest rejeita uppercase: valid={i.get('valid')} approved={i.get('approved')} reason={i.get('reason')}",
    )
    resigned_case(
        "RT-005",
        lambda m: m["metrics_payload"].update(pii_redacted=False),
        "unredacted_pii_rejected_tier4",
    )
    resigned_case(
        "RT-006",
        lambda m: m["metrics_payload"].update(real_external_send=True),
        "unapproved_external_send_rejected_tier4",
    )
    resigned_case(
        "RT-007a",
        lambda m: m["metrics_payload"].pop("operator_approved", None),
        "missing_operator_approved_flag",
    )
    resigned_case(
        "RT-007b",
        lambda m: m["metrics_payload"].update(operator_id=""),
        "missing_operator_id",
    )
    resigned_case(
        "RT-008",
        lambda m: m.update(status="pending"),
        None,
        expect_verify_reason="receipt_not_verified",
    )
    resigned_case(
        "RT-009",
        lambda m: m.update(producer_system="mdmv-autonoma"),
        "invalid_producer_system",
    )

    # RT-010: envelope incompleto (checagem de envelope precede a assinatura).
    incomplete = {k: v for k, v in fixture.items() if k not in ("ativo_id", "artifacts_hash")}
    v = verify(incomplete, secret=secret)
    missing = v.get("missing_fields") or []
    check(
        "RT-010",
        v.get("valid") is False
        and v.get("reason") == "missing_required_fields"
        and "ativo_id" in missing
        and "artifacts_hash" in missing,
        f"reason={v.get('reason')} missing={missing}",
    )

    # RT-011: estacao invalida (envelope precede a assinatura).
    bad_station = {**fixture, "station": "s3_verification"}
    v = verify(bad_station, secret=secret)
    check(
        "RT-011",
        v.get("valid") is False and v.get("reason") == "invalid_station",
        f"reason={v.get('reason')}",
    )

    # RT-012: correlacao com o esperado (fixture valida, assinatura ok).
    v1 = verify(fixture, secret=secret, expected_work_order_id="wo-outro")
    v2 = verify(fixture, secret=secret, expected_station="S4_MONETIZATION")
    check(
        "RT-012",
        v1.get("reason") == "work_order_mismatch"
        and v2.get("reason") == "station_mismatch",
        f"work_order={v1.get('reason')} station={v2.get('reason')}",
    )

    # RT-013: segredo ausente.
    v = verify(fixture, secret="")
    check(
        "RT-013",
        v.get("valid") is False and v.get("reason") == "missing_hmac_secret",
        f"reason={v.get('reason')}",
    )

    # RT-014: auditoria no ingest feliz (store falso em memoria, sem I/O).
    events: list[tuple[str, dict]] = []

    class FakeStore:
        def append_audit_event(self, kind, payload):
            events.append((kind, payload))

    i = ingest(fixture, secret=secret, audit_store=FakeStore())
    payload = events[0][1] if events else {}
    check(
        "RT-014",
        i.get("approved") is True
        and len(events) == 1
        and events[0][0] == "flora_hitl_receipt_ingested"
        and payload.get("work_order_id") == fixture["work_order_id"]
        and payload.get("ativo_id") == fixture["ativo_id"]
        and payload.get("operator_id") == fixture["metrics_payload"]["operator_id"]
        and payload.get("operator_approved") is True
        and payload.get("next_stage") == "s4_monetization",
        f"events={len(events)} payload_keys={sorted(payload)}",
    )
    return results


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    secret, signature, canonical, unsigned = load_flora_vector()
    fixture = {**unsigned, "signature_hmac": signature}

    loaded = load_autonoma()
    if loaded is None:
        print("SKIP: arvore MDMV-Autonoma nao encontrada (defina AUTONOMA_ROOT)")
        return 2
    verify, ingest = loaded

    if args.self_test:
        corrupted = copy.deepcopy(fixture)
        corrupted["signature_hmac"] = "0" * 64
        results = evaluate(corrupted, secret, verify, ingest, canonical, signature)
        rt001 = next(ok for sid, ok, _ in results if sid == "RT-001")
        if rt001:
            print("SELF-TEST FAIL: harness nao detectou assinatura corrompida")
            return 1
        print("SELF-TEST PASS: RT-001 detecta assinatura corrompida")
        return 0

    results = evaluate(fixture, secret, verify, ingest, canonical, signature)
    failures = 0
    for sid, ok, detail in results:
        print(f"{sid}: {'PASS' if ok else 'FAIL'} — {detail}")
        failures += 0 if ok else 1
    print(f"roundtrip: {len(results) - failures}/{len(results)} PASS")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
