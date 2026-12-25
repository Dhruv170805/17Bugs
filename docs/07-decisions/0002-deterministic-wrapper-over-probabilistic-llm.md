# ADR-0002: Deterministic System Wrapper Over Probabilistic LLM

- **Status:** Accepted (Phase 0 Plan)
- **Date:** 2026-12-25

## Context
The user requires deterministic, proved results rather than probabilistic guesswork.

## Options Considered
1. Claim a raw LLM is 100% deterministic — **Rejected** (technically false).
2. Rely on prompt engineering alone — **Rejected** (cannot guarantee valid code, security, or tests).
3. **Wrap `temp=0`, `seed=42`, GBNF-constrained LLM in deterministic Rust gates (Chosen).**

## Decision
Every model output is treated as an **untrusted candidate** until it passes:
1. Strict GBNF/JSON + `serde`/Pydantic schema validation
2. 10-lens Devil Review Council
3. Non-shell allowlisted compiler/test proof gate (`exit 0`)
4. SHA-256 content-addressed artifact hashing

## Consequences
- Slower execution than single-shot chat (explicitly accepted by user).
- Honest, reproducible, verifiable engineering outcomes with zero silent regressions.
