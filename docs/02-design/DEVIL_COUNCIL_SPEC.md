# 10-Lens Multi-Devil Council Specification — 17 Bugs

Every artifact passes through **all 10 lenses** deterministically inside `crates/bugs17-council`. A single `BLOCKED` verdict halts patching, learning, and deployment until fixed.

| # | Lens ID | Focus Area | Automatic `BLOCKED` Triggers |
| :-: | :--- | :--- | :--- |
| 1 | `devil-dev` | Architecture & Maintainability | File `> 500` LOC, explicit `any`, `#![allow(unsafe_code)]`, missing module boundaries |
| 2 | `devil-security` | Security & Injection | Secret regex match, `eval()`, `shell=True`, path traversal `../`, unsanitized HTML |
| 3 | `devil-privacy` | Privacy & Legal | Cloud endpoint active while `offline_only=true`, unauthorized telemetry, missing consent |
| 4 | `devil-hardware` | M4 16 GB Memory & Mobile | Loading multiple local LLMs concurrently, unbounded cache/history, missing `320px` layout |
| 5 | `devil-network` | Reliability & Timeouts | Binding to `0.0.0.0`, external HTTP call without timeout or abort/retry bound |
| 6 | `devil-ux` | UI/UX, HIG & A11y | `transition-all`, raw `#000000/#ffffff`, contrast `< 4.5:1`, touch target `< 44pt` |
| 7 | `devil-qa` | Testing & Verification | Missing acceptance criteria, weakened/deleted tests, missing proof gate receipt |
| 8 | `devil-sre` | Ops, Health & Rollback | Missing rollback command, undocumented env var, missing health check |
| 9 | `devil-honesty` | Cost & Determinism Truth | Claiming raw LLM is "100% deterministic" or "AGI", unbudgeted paid API dependency |
| 10 | `devil-scope` | Scope-Cutter | Always emits `REJECTED` list of unnecessary complexity cut before coding |

## Verdict Aggregation Rule
- `overall_verdict = BLOCKED` if any lens `1..9` returns `BLOCKED`.
- `overall_verdict = APPROVED` only when lenses `1..9` all return `APPROVED` (Lens `10` always records explicit rejections).
- Every run outputs a deterministic `spec_hash` (SHA-256) and immutable JSON receipt stored in SQLite `COUNCIL_RUNS`.
