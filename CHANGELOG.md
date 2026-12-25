# Changelog

All notable changes to **17 Bugs** follow [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and Semantic Versioning.

## [0.1.0-m1-day1] - 2026-12-25

### Added

- Initialized standalone `17Bugs` Rust Cargo workspace (`Cargo.toml`, `Cargo.lock`) with `#![forbid(unsafe_code)]`, `clippy::unwrap_used = "deny"`, and `clippy::expect_used = "deny"`.
- Implemented `crates/bugs17-core`: `error.rs`, `hash.rs` (SHA-256 + canonical JSON), `sandbox.rs` (path/symlink escape blocker), `scanner.rs` (secret/injection rules), and `intent.rs` (Damerau-Levenshtein + backtick-shielded personal lexicon normalizer).
- Fixed `clippy::lint-groups-priority` in `Cargo.toml` (`all = { level = "warn", priority = -1 }`).

### Verified

- `cargo check --workspace && cargo clippy --all-targets -- -D warnings && cargo test --workspace` — **exit `0` (8/8 tests passed)**.

## [0.1.0-plan] - 2026-12-25

### Added

- Complete 4-phase engineering documentation suite (`docs/01-planning/` through `docs/07-decisions/`).
- Verified Apple M4 (16 GB RAM), `rustc 1.95.0`, `Python 3.13.12`, and `uv` toolchain inventory.
- Full 7-stage lifecycle specification: Problem Statement → Design/UI-UX → 10-Lens Devil Council → Deterministic Code → Proof Gate → Deploy & Rollback → Monitoring & Self-Learning.
- Hybrid Rust + Python + LLM grammar architecture with 3 formal ADRs.
- Complete failure, attack, offline, and edge-case scenario matrix (`SCENARIO_MATRIX.md`).
- Locked all 15/15 architecture, model (`14B` inference + `7B`/`3B` LoRA), TUI-first, air-gapped zero-cloud, `10`-retry repair, cross-platform, and Light/Dark decisions (`OPEN_QUESTIONS_AND_DECISIONS.md`).
- Added **CodeGraph incremental AST auto-indexing**, **versioned code/design memory (`v1 → v2`)**, **offline local image generator (`mflux`/`diffusers` with RAM swap)**, **Ask-User-First interactive gate**, and **Human-Brain-First Learning Manifesto** (`D16–D20`).
- Added **Icons, Emojis, Photos & Logo Studio Skill** specification (`D21`).
- Added **Typography, HTML/CSS/JS, Responsive Resolution & Precision QA Skill** specification (`D22`).
- Added **Markdown Warning Rules (`MD-001`–`MD-010`) & User Skill Pack Registry** (`D23`).
- Added **GitHub & Open Skills Safe Ingestion Pipeline** (`D24`) preserving the air-gapped runtime (`D13`).
- Added **Open Coding Models, Meta Astryx, Chrome Modern Web, Apple Fluid Physics & UI Math Skill Pack** (`D25`).
- Added **80–90% `pass@verify` Accuracy Strategy, Proprietary Model Reality & Major Engineering Skill Packs** (`D26`).
- Locked final pre-requirement security, backup, Git, memory, training, and pacing decisions (`D27`–`D34`) and created the **Day 1–90 Execution Plan** (`DAY_WISE_EXECUTION_PLAN.md`).
- Added **Language Support Matrix, Offline Spell Auto-Correct & Personal Intent Learning Engine** (`D35`).
- Added **Stage 0 Mutual 80%+ Clarity Gate, Live `.md` Doc Sync & `.gitignore` / `.env.example` Repo Hygiene First** (`D36`).
- Added **Tech Stack Guide Gate, Parallel Auto-Doc Sync, Auto-Summary Rollover, Background Worker/Checkpoints, Live Interrupts, Brutal Honesty & Zero Muted Warnings/Errors** (`D37`–`D40`).
- Locked all **12/12 deep LLM & coding-model internals** (`G01`–`G12` → `D41`–`D44`): native `mlx-lm` serving, Search/Replace patches, batched validated tool calls, `8192` `q8_0` KV cache, `50/25/15/10` dataset mix, repo-grouped split, 100-task frozen eval, loop watchdog, topological multi-file edits, and `a`/`f`/`r` TUI labels.
- Locked **Round-2 deep ML internals** (`G13`–`G22` → `D45`–`D48`): all-linear LoRA + `mask_prompt=True`, 20% replay buffer, Best-of-3 after attempt 2, `14B Q4_K_M` + `7B Q8_0` profiles, weight pinning, priority truncation, AST pre-write check, and extended eval metrics.
