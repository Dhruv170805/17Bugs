# 17 Bugs — Master Stage Checklist

## Phase 0: Blueprint & Documentation (Current)

- [x] Verify Apple M4 16 GB, `rustc 1.95.0`, `cargo`, `Python 3.13.12`, `uv`.
- [x] Author complete 4-phase `.md` documentation suite (`01-planning` to `07-decisions`).
- [x] Document every requirement, feature, scenario, Devil Council lens, and ADR.
- [x] User review & sign-off: **all 15/15 foundational decisions locked (`0` open questions)**. Ready to start Milestone 1.

## Milestone 1: Rust Core Deterministic Engine (`crates/`)

- [x] Initialize Cargo workspace (`bugs17-core` live; `bugs17-graph`, `bugs17-council`, `bugs17-proof`, `bugs17-store`, `bugs17-cli`, `bugs17-tui`, `bugs17-server` queued next).
- [x] Enforce `#![forbid(unsafe_code)]`, `unwrap_used = "deny"`, `expect_used = "deny"`, and `clippy --all-targets -- -D warnings` (exit `0`).
- [x] **Days 1–4 core primitives:** SHA-256 + canonical JSON (`hash.rs`), path/symlink sandbox (`sandbox.rs`), secret/injection scanner (`scanner.rs`), and offline Damerau-Levenshtein + code-shielded lexicon normalizer (`intent.rs`) — **8/8 tests passing**.
- [ ] Implement versioned snapshot timeline (`v1 → v2`) and SQLite WAL ledger (`bugs17-store`).
- [ ] Implement **CodeGraph** incremental Tree-sitter AST auto-indexer (`codegraph.db`) + `impact` blast-radius query.
- [ ] Implement 10-Lens Devil Review Council + Ask-User-First & Human-Brain-First (`Mentor` / `Deep Study`) policy gates.

## Milestone 2: Allowlisted Proof Gate & Repair Loop

- [ ] Implement non-shell `std::process::Command` allowlisted runner (`cargo`, `pytest`, `ruff`, `tsc`).
- [ ] Implement deterministic bounded repair loop (max N iterations, fail-closed on budget exhaustion).
- [ ] Record full SHA-256 proof receipts and exit codes in SQLite/JSONL.

## Milestone 3: LLM Language Contracts & Grammar Layer (`models/`)

- [ ] Create `models/Modelfile.17bugs` with `temperature=0`, `top_k=1`, `seed=42`, `num_ctx=8192`.
- [ ] Author strict GBNF/JSON schemas for `SpecOutput`, `DesignOutput`, `CouncilOutput`, `PatchOutput`, and `RepairOutput`.
- [ ] Add golden replay fixtures to test grammar enforcement.

## Milestone 4: Python AI, Inference Bridge & UI/UX Analyzer (`ml/`)

- [ ] Implement `ml/bridge/` (Ollama + llama.cpp + MLX local adapters + offline rule fallback).
- [ ] Implement `ml/design_audit/` (WCAG contrast, 8pt spacing, semantic token & responsive checks).
- [ ] Implement strict Pydantic v2 contracts synced with Rust `serde` types.

## Milestone 5: Closed-Loop Self-Learning & Eval Promotion

- [ ] Enforce strict ingestion gate: `councilVerdict == APPROVED` AND `proofExitCode == 0`.
- [ ] Implement offline hybrid pattern recall (SQLite FTS5 BM25 + token overlap).
- [ ] Implement `ml/training/train_lora.py` for Apple M4 16 GB (`mlx-lm` 4-bit LoRA).
- [ ] Implement `ml/eval/promote.py` — promote new adapter **only** if benchmark score >= baseline and zero security regressions.

## Milestone 6: Deploy, Rollback & Monitoring

- [ ] Implement atomic release manifest generator + SHA-256 checksums + symlink swap.
- [ ] Implement one-command rollback and backup/restore commands.
- [ ] Implement structured JSONL telemetry, RAM/latency monitor, and health endpoint.

## Milestone 7: End-to-End Verification & UI Workbench

- [ ] Connect local Web/TUI workbench UI to `127.0.0.1` Rust loopback server.
- [ ] Pass full `SCENARIO_MATRIX.md` test suite (exit `0`).
- [ ] Freeze `v1.0.0` release manifest with full audit trail.
