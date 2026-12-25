# Implementation Plan & Milestones — 17 Bugs

> Status: **Waiting for plan sign-off before writing implementation code.**
> Each milestone has a mandatory **exit-`0` Proof Gate** before the next milestone begins.

## Milestone Sequence

| Milestone | Scope | Primary Language | Exit-`0` Proof Gate |
| :--- | :--- | :--- | :--- |
| **M0: Blueprint** | Complete 4-phase `.md` suite, ADRs, requirements, scenarios | Markdown | All planned docs present, zero broken relative links |
| **M1: Rust Core** | Cargo workspace: `core` (SHA-256, sandbox), `store` (SQLite WAL + JSONL), `council` (10 lenses) | Rust (`1.95.0`) | `cargo clippy --all-targets -- -D warnings && cargo test` |
| **M2: Proof & Repair** | Allowlisted `Command` runner, artifact receipts, bounded repair loop | Rust | Injection, timeout, non-zero & recovery tests exit `0` |
| **M3: LLM Contracts** | `Modelfile.17bugs`, GBNF/JSON schemas, golden replay fixtures | LLM / JSON / GBNF | Schema parse + replay hash verification exit `0` |
| **M4: Python ML Bridge** | Ollama/MLX/fallback bridge, Pydantic contracts, UI/UX contrast & HIG auditor | Python (`3.13`) | `ruff check && pytest` exits `0` |
| **M5: Self-Learning** | Exit-0 ingestion gate, FTS5 pattern recall, `train_lora.py`, `promote.py` eval harness | Rust + Python | Negative gate test + MLX dry-run + eval test exit `0` |
| **M6: Deploy & Monitor** | Atomic release manifests, rollback command, backup/restore, telemetry, health API | Rust | Swap + rollback + corrupted-log recovery tests exit `0` |
| **M7: Workbench UI** | Thin local UI consuming `127.0.0.1` Rust API + sandboxed live preview | Web / TUI | Full `SCENARIO_MATRIX.md` E2E verification exit `0` |

## Execution Policy ("Slow & Right > Fast & Fragile")
- Never skip a milestone gate to move faster.
- Every root cause bug discovered during verification is added as a permanent regression test AND recorded in `docs/07-decisions/` or `CHANGELOG.md`.
- Only one local LLM is loaded in memory at a time on Apple M4 16 GB.
- During M5 fine-tuning, the inference server is paused automatically so peak RAM stays safely inside 16 GB.
