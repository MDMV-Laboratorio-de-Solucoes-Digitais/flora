#!/usr/bin/env python3
"""Switch required status contexts to the B3 aggregators (spec 227).

Reads live branch protection for dev/main, rebuilds a PUT payload that
preserves every other setting (GET returns {url, enabled} objects and full
user/team objects; PUT requires booleans and login/slug arrays), validates
both payloads, and only then — with APPLY=true — PUTs both branches and
verifies the result. Dry-run (default) prints live vs desired contexts and
the built payloads without mutating anything. The token is consumed only
via the gh CLI environment (GH_TOKEN); it is never printed.
"""

import json
import os
import subprocess
import sys
import tempfile

DESIRED_CONTEXTS = ["ci-gate", "rust-gate"]
BRANCHES = ("dev", "main")


def gh_api(method: str, path: str, payload: dict | None = None) -> dict:
    cmd = ["gh", "api", path]
    if method != "GET":
        cmd = ["gh", "api", "-X", method, path]
    if payload is not None:
        with tempfile.NamedTemporaryFile(
            "w", suffix=".json", delete=False
        ) as handle:
            json.dump(payload, handle)
            tmp_path = handle.name
        cmd += ["--input", tmp_path]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(f"gh api {method} {path} failed: {proc.stderr.strip()[:300]}")
    return json.loads(proc.stdout or "{}")


def _enabled(value: object) -> bool:
    if isinstance(value, dict):
        return bool(value.get("enabled", False))
    return bool(value)


def _people(items: object, field: str) -> list[str]:
    if not isinstance(items, list):
        return []
    return [item[field] for item in items if isinstance(item, dict) and field in item]


def _restrictions(obj: object) -> dict | None:
    if not isinstance(obj, dict):
        return None
    return {
        "users": _people(obj.get("users"), "login"),
        "teams": _people(obj.get("teams"), "slug"),
        "apps": _people(obj.get("apps"), "slug"),
    }


def build_payload(protection: dict) -> dict:
    checks = protection.get("required_status_checks")
    if not isinstance(checks, dict) or "strict" not in checks or not isinstance(
        checks.get("contexts"), list
    ):
        raise SystemExit(
            "fail closed: live protection has no valid required_status_checks"
        )
    reviews = protection.get("required_pull_request_reviews")
    reviews_out = None
    if isinstance(reviews, dict):
        empty = {"users": [], "teams": [], "apps": []}
        reviews_out = {
            "dismissal_restrictions": _restrictions(
                reviews.get("dismissal_restrictions")
            )
            or empty,
            "dismiss_stale_reviews": bool(reviews.get("dismiss_stale_reviews", False)),
            "require_code_owner_reviews": bool(
                reviews.get("require_code_owner_reviews", False)
            ),
            "require_last_push_approval": bool(
                reviews.get("require_last_push_approval", False)
            ),
            "required_approving_review_count": int(
                reviews.get("required_approving_review_count", 0)
            ),
            "bypass_pull_request_allowances": _restrictions(
                reviews.get("bypass_pull_request_allowances")
            )
            or empty,
        }
    payload = {
        "required_status_checks": {
            "strict": bool(checks["strict"]),
            "contexts": DESIRED_CONTEXTS,
        },
        "enforce_admins": _enabled(protection.get("enforce_admins")),
        "required_pull_request_reviews": reviews_out,
        "restrictions": _restrictions(protection.get("restrictions")),
        "required_conversation_resolution": _enabled(
            protection.get("required_conversation_resolution")
        ),
        "required_linear_history": _enabled(
            protection.get("required_linear_history")
        ),
        "allow_force_pushes": _enabled(protection.get("allow_force_pushes")),
        "allow_deletions": _enabled(protection.get("allow_deletions")),
        "block_creations": _enabled(protection.get("block_creations")),
        "lock_branch": _enabled(protection.get("lock_branch")),
        "lock_in_progress": _enabled(protection.get("lock_in_progress")),
        "allow_fork_syncing": _enabled(protection.get("allow_fork_syncing")),
    }
    # Type validation before any PUT: booleans must be booleans, contexts exact.
    for key, value in payload.items():
        if key == "required_status_checks":
            assert isinstance(value["strict"], bool)
            assert value["contexts"] == DESIRED_CONTEXTS
        elif key in ("required_pull_request_reviews", "restrictions"):
            assert value is None or isinstance(value, dict)
        else:
            assert isinstance(value, bool), f"{key} must be bool, got {type(value)}"
    return payload


def main() -> int:
    repo = os.environ.get("GITHUB_REPOSITORY", "")
    if not repo:
        proc = subprocess.run(
            ["gh", "repo", "view", "--json", "nameWithOwner", "--jq", ".nameWithOwner"],
            capture_output=True,
            text=True,
        )
        repo = proc.stdout.strip()
    if not repo:
        raise SystemExit("fail closed: repository name unavailable")

    apply = os.environ.get("APPLY", "false") == "true"
    payloads: dict[str, dict] = {}
    # Preflight: build and validate BOTH payloads before any PUT.
    for branch in BRANCHES:
        live = gh_api("GET", f"repos/{repo}/branches/{branch}/protection")
        live_contexts = live["required_status_checks"]["contexts"]
        payload = build_payload(live)
        payloads[branch] = payload
        print(f"== {branch} ==")
        print(f"live contexts:    {','.join(sorted(live_contexts))}")
        print(f"desired contexts: {','.join(DESIRED_CONTEXTS)}")
        print(f"payload: {json.dumps(payload, sort_keys=True)}")

    if not apply:
        print("dry-run: no change applied (dispatch again with apply=true in the switch window)")
        return 0

    for branch in BRANCHES:
        gh_api(
            "PUT",
            f"repos/{repo}/branches/{branch}/protection",
            payloads[branch],
        )
        print(f"PUT applied for {branch}")

    failed = False
    for branch in BRANCHES:
        after = gh_api("GET", f"repos/{repo}/branches/{branch}/protection")
        contexts = after["required_status_checks"]["contexts"]
        if sorted(contexts) != sorted(DESIRED_CONTEXTS):
            print(
                f"VERIFY FAILED for {branch}: contexts={contexts} "
                "(partial switch possible — inspect live protection before retrying)",
                file=sys.stderr,
            )
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
