# ADR-0001: Hybrid Rust + Python + LLM Grammar Architecture

- **Status:** Accepted (Phase 0 Plan)
- **Date:** 2026-12-25

## Context
We need a single offline-first platform (**17 Bugs**) on Apple M4 (16 GB RAM) that combines ultra-reliable deterministic engineering enforcement with local LLM inference, UI/UX auditing, and Apple Silicon LoRA self-learning.

## Options Considered
1. **Pure Python:** Fast ML integration, weaker memory/concurrency guarantees and slower CLI/sandbox tooling.
2. **Pure Rust:** Maximum safety and determinism, immature LoRA fine-tuning ecosystem compared to Python `mlx-lm`.
3. **Hybrid Rust Core + Python ML + LLM Grammars (Chosen):** Each language does strictly what it is best at.

## Decision
- **Rust** owns all deterministic logic, security boundaries, sandboxing, SQLite WAL + FTS5 storage, 10-lens Devil Council, allowlisted proof runner, deploy/rollback, and loopback API.
- **Python** owns inference adapters, UI/UX contrast math, `mlx-lm` 4-bit LoRA training, and eval benchmarks.
- **LLM layer** owns `Modelfile.17bugs` and strict GBNF/JSON schemas.

## Consequences
- Slight IPC boundary complexity (solved cleanly with typed JSON-RPC over stdin/stdout + Pydantic/`serde` parity tests).
- Dramatically stronger safety, offline speed, and zero-GC reliability under 16 GB RAM.
