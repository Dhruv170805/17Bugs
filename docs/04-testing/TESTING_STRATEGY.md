# Testing & Verification Strategy — 17 Bugs

## Verification Pyramid
| Layer | Tooling | Mandatory Pass Condition |
| :--- | :--- | :--- |
| Rust Unit & Property | `cargo test --workspace` | Exit `0`, covers hashes, sandbox, council, proofs |
| Rust Static Safety | `cargo clippy --all-targets -- -D warnings` | Zero warnings, `#![forbid(unsafe_code)]` |
| Python Unit & Contract | `pytest` + `ruff check` | Exit `0`, Pydantic ↔ Rust JSON parity |
| Grammar & Replay | Golden fixtures | Same input + seed + grammar => byte-identical parse & council hash |
| Security Negative | Attack test suite | Blocks `../`, `eval()`, `rm -rf`, secret leaks, bad HTML |
| Offline Integration | Loopback test without WAN | All 7 lifecycle stages operate with network disabled |
| Model Eval Gate | `ml/eval/promote.py` | Candidate `>=` baseline & `0` security regressions |

## Deterministic Proof Rule
No task, patch, release, or adapter is considered "done" without pasted command output showing **exit `0`**.
