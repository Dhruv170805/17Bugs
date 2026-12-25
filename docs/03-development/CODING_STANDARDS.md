# Coding Standards — 17 Bugs

## 1. Rust (`crates/`)
- `#![forbid(unsafe_code)]` at crate root.
- `cargo clippy --all-targets -- -D warnings` must pass with exit `0`.
- Use typed errors via `thiserror` in libraries and structured context in CLI/server.
- Never `.unwrap()` or `.expect()` on runtime user input or external IO.
- Never invoke `sh -c`; always pass explicit argument arrays to `std::process::Command`.
- Files kept under `500` LOC with focused single-responsibility modules.

## 2. Python (`ml/`)
- Full strict type hints (`from __future__ import annotations`).
- Runtime schemas validated with **Pydantic v2** matching Rust `serde` field names.
- Zero `shell=True` in `subprocess.run(...)`.
- Lint and format cleanly with `ruff check`.
- Deterministic RNG seeding (`seed=42`) across dataset splits and training scripts.

## 3. LLM Language & Grammars (`models/`)
- Always pin `temperature 0`, `top_k 1`, `top_p 1`, and `seed 42`.
- Every structured task maps to an explicit GBNF/JSON grammar schema.
- System prompts never override Rust security policies or proof requirements.
