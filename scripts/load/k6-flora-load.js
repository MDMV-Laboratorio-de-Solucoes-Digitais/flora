// Flora Seed load harness (spec 210).
//
// Extracted from the approved design in
// docs/research/2026-11-16-031-load-restore-feasibility.md §5.6, with its
// corrections applied (C2: discardResponseBodies, no sleep() pacing) and
// thresholds A1/A2 (§7): p95 < 300 ms, p99 < 1000 ms, errors < 1%.
//
// Run via scripts/load/run-seed-load.sh — the fail-closed guardrails
// (target denylist, caps) live there; invoking k6 directly bypasses them.
// Only with k6 on a separate GENERATOR host: running the generator on the
// target machine shifts the measurement (031 §5/§7). Results from any
// other setup are bounded-smoke evidence only and must be labeled [NV],
// never 2 vCPU/4 GB load validation.

import http from 'k6/http';
import { check } from 'k6';

const BASE_URL = __ENV.FLORA_LOAD_BASE_URL;
const TOKEN = __ENV.FLORA_LOAD_TOKEN;
const RATE = Number(__ENV.FLORA_LOAD_RATE || 5);
const DURATION_SECS = Number(__ENV.FLORA_LOAD_DURATION_SECS || 30);
const MAX_VUS = Number(__ENV.FLORA_LOAD_MAX_VUS || 40);

export const options = {
  discardResponseBodies: true,
  scenarios: {
    api: {
      executor: 'constant-arrival-rate', // open-loop; no sleep(): the arrival rate paces iterations
      rate: RATE,
      timeUnit: '1s',
      duration: `${DURATION_SECS}s`,
      // Pool nasce inteiro dentro do cap do operador: pré-alocar só 5 VUs
      // fazia o scale-up sob demanda dropar a 1ª iteração agendada com o
      // pool ocupado (run 49282216411: dropped=1 no 1º segundo, exit 99 com
      // checks 300/300). Pré-alocar não gera requests — só elimina a janela
      // de inicialização; rate e thresholds ficam intactos.
      preAllocatedVUs: MAX_VUS,
      maxVUs: MAX_VUS,
    },
  },
  thresholds: {
    http_req_failed: ['rate<0.01'],
    http_req_duration: ['p(95)<300', 'p(99)<1000'],
    checks: ['rate==1'],
    // 031 A3: achieved rate within ±10% of target guards generator
    // saturation (2 requests per iteration); dropped iterations fail too.
    http_reqs: [`rate>=${RATE * 2 * 0.9}`],
    dropped_iterations: ['count==0'],
  },
};

export default function () {
  let res = http.get(`${BASE_URL}/health/ready`, { tags: { ep: 'ready' } });
  check(res, { 'ready 200': (r) => r.status === 200 });

  // The organization comes from the verified session token itself; no
  // X-Organization-ID header is sent (it is not an authorization input).
  res = http.get(`${BASE_URL}/api/v1/workspaces`, {
    headers: { Authorization: `Bearer ${TOKEN}` },
    tags: { ep: 'workspaces' },
  });
  check(res, { 'workspaces 200': (r) => r.status === 200 });
}
