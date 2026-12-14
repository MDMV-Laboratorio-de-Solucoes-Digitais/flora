#!/usr/bin/env bash
# Flora Seed load harness runner (spec 210) — fail-closed by design.
#
# Extracted from docs/research/2026-11-16-031-load-restore-feasibility.md
# (§5.6 corrected script, §7 thresholds A1/A2). Read scripts/load/README.md
# before running anything: the generator must be a DIFFERENT host than the
# target, and the target must be a real 2 vCPU / 4 GB Seed-class host with
# compose caps enforced. Any run outside those conditions is smoke evidence
# only and must be labeled [NV], never load validation.
set -euo pipefail

die() {
	echo "run-seed-load: REFUSED: $*" >&2
	exit 2
}

# 1) Explicit opt-in: generating load is never the default.
[ "${ALLOW_LOAD:-}" = "1" ] || die "ALLOW_LOAD=1 is required (this generates real load)."

# 2) Explicit target (no default), normalized (no trailing slash).
BASE_URL="${FLORA_LOAD_BASE_URL:-}"
[ -n "$BASE_URL" ] || die "FLORA_LOAD_BASE_URL is required (explicit target, no default)."
BASE_URL="${BASE_URL%/}"

# 3) Production denylist (exact project hosts). Hostnames are
#    case-insensitive, so the match runs on a lowercased copy — an uppercase
#    host must not slip past. A second explicit opt-in is still required,
#    and even then it should only happen with SWE approval.
BASE_URL_LOWER="$(printf '%s' "$BASE_URL" | tr '[:upper:]' '[:lower:]')"
case "$BASE_URL_LOWER" in
*flora.mdmv.qzz.io* | *flora-api.mdmv.qzz.io*)
	[ "${ALLOW_PROD_LOAD:-}" = "1" ] || die "target looks like production ($BASE_URL); ALLOW_PROD_LOAD=1 only with SWE approval."
	;;
esac

# 4) Numeric caps: defaults mirror the 031 design; ceilings are hard.
RATE="${FLORA_LOAD_RATE:-5}"
DURATION_SECS="${FLORA_LOAD_DURATION_SECS:-30}"
MAX_VUS="${FLORA_LOAD_MAX_VUS:-40}"
for spec in "RATE:$RATE:1:50" "DURATION_SECS:$DURATION_SECS:1:300" "MAX_VUS:$MAX_VUS:1:100"; do
	IFS=: read -r name value min max <<<"$spec"
	case "$value" in
	'' | *[!0-9]*) die "$name must be an integer in [$min, $max] (got: $value)." ;;
	esac
	[ "$value" -ge "$min" ] && [ "$value" -le "$max" ] || die "$name=$value outside allowed range [$min, $max]."
done

# 5) Token: presence only. It is never printed; only a sha256 fingerprint
#    prefix is shown (031 §5.3 pattern).
TOKEN="${FLORA_LOAD_TOKEN:-}"
[ -n "$TOKEN" ] || die "FLORA_LOAD_TOKEN is required (org-scoped bearer token; keep it in env, never echo)."
# A token carrying CR/LF would split the Authorization header in curl (the
# preflight could pass on the first line while k6 rejects the value) —
# refuse whitespace-bearing values outright (ACR bug 227 r1).
case "$TOKEN" in
*[[:space:]]*) die "FLORA_LOAD_TOKEN contains whitespace/CR/LF; use the raw token value." ;;
esac
FINGERPRINT="$(printf '%s' "$TOKEN" | sha256sum | cut -c1-12)" || die "failed to fingerprint token (sha256sum unavailable?)."
echo "run-seed-load: target=$BASE_URL rate=$RATE/s duration=${DURATION_SECS}s maxVUs=$MAX_VUS token=sha256:${FINGERPRINT}…"

# 6) k6 must exist on THIS (generator) host. Never install it on the target.
command -v k6 >/dev/null 2>&1 || die "k6 not found in PATH. Install it on the generator host only; see scripts/load/README.md."

# 6b) Token preflight: one authenticated GET to the same endpoint the scenario
# uses. An expired/invalid org-scoped token must fail HERE (exit 2, no load
# generated), not mid-run as indistinguishable check failures (observed
# 2026-12-14, run 49322147011: secret minted ~3h earlier, session expired,
# workspaces checks 0/151 surfaced only in the aggregated k6 summary).
command -v curl >/dev/null 2>&1 || die "curl not found in PATH (required for the token preflight)."
# (--disable ignores ~/.curlrc so the preflight follows the same path as k6;
# the header travels in argv for this one short-lived same-uid call — the
# response body is discarded and never echoed.)
PREFLIGHT_CODE="$(curl --disable -s -o /dev/null -w '%{http_code}' --max-time 15 -H "Authorization: Bearer $TOKEN" "$BASE_URL/api/v1/workspaces" || true)"
case "$PREFLIGHT_CODE" in
'' | *[!0-9]*) PREFLIGHT_CODE=000 ;;
esac
[ "$PREFLIGHT_CODE" = "200" ] || die "token preflight failed (HTTP $PREFLIGHT_CODE); re-mint an org-scoped token (password login -> select-organization) and update FLORA_LOAD_TOKEN."
echo "run-seed-load: token preflight ok (HTTP 200)"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)" || die "cannot resolve script directory."
RESULTS_DIR="${FLORA_LOAD_RESULTS_DIR:-$SCRIPT_DIR/results}"
mkdir -p "$RESULTS_DIR" || die "cannot create results directory: $RESULTS_DIR."
OUT_FILE="$RESULTS_DIR/k6-$(date -u +%Y%m%dT%H%M%SZ)-$$.json" || die "cannot timestamp results file."

echo "run-seed-load: writing results to $OUT_FILE (k6 exit 99 = threshold violation)"
FLORA_LOAD_BASE_URL="$BASE_URL" \
	FLORA_LOAD_TOKEN="$TOKEN" \
	FLORA_LOAD_RATE="$RATE" \
	FLORA_LOAD_DURATION_SECS="$DURATION_SECS" \
	FLORA_LOAD_MAX_VUS="$MAX_VUS" \
	k6 run --out json="$OUT_FILE" "$SCRIPT_DIR/k6-flora-load.js"
