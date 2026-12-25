# ADR-0003: Offline-First Exit-0 Closed-Loop Self-Learning

- **Status:** Accepted (Phase 0 Plan)
- **Date:** 2026-12-25

## Context
The user wants **17 Bugs** to continuously learn patterns and improve offline without internet.

## Options Considered
1. Learn from every chat message blindly — **Rejected** (model collapse & poisoning from bugs).
2. Send user data to cloud fine-tuning APIs — **Rejected** (violates offline-first privacy).
3. **Proof-gated local SQLite FTS5 memory + Apple M4 `mlx-lm` 4-bit LoRA + eval promotion gate (Chosen).**

## Decision
- Ingest a trace **only** if `council_verdict == APPROVED` AND `proof_exit_code == 0`.
- Deduplicate by SHA-256 `content_hash` and index in SQLite FTS5 for instant offline recall.
- Train 4-bit LoRA adapters locally with `mlx-lm` (`batch_size=1`, inference paused during training).
- Promote an adapter **only** after golden eval score `>= baseline` and zero security failures.

## Consequences
- Slower learning velocity than blind ingestion, but every learned pattern is **proved correct** and reversible.
