# Background Worker, Checkpointing, Queue, Auto-Summary & Brutal Honesty Spec — 17 Bugs

> Ensures **`17 Bugs`** never loses work, never hides errors, never forgets past sessions, keeps docs synced automatically, and always tells you the **unfiltered engineering truth**.

---

## 1. Tech Stack Decision Guide First (`Stage 0`)
Before locking a project's stack, `17 Bugs` **always**:
1. Asks constraints (target OS, RAM/CPU, offline needs, team familiarity, latency, licensing).
2. Presents a **concise comparison table** (`Options · Pros · Cons · Memory/Speed · Maintenance Risk`).
3. Waits for the user's explicit choice, then writes an ADR (`docs/07-decisions/NNNN-tech-stack.md`).

---

## 2. Parallel Auto-Doc Sync
Every completed task or decision updates its tracking docs **in the exact same pass** (never "later"):
- `TODO.md` (flip `[ ]` → `[x]`)
- `CHANGELOG.md` (timestamped entry)
- `docs/01-planning/OPEN_QUESTIONS_AND_DECISIONS.md` (locked decisions)
- `docs/07-decisions/NNNN-*.md` (ADR when a tradeoff changed)
- Runs `MD-001`–`MD-010` deterministic doc check before closing the task.

---

## 3. Auto-Summarize & Seamless Session Rollover (Long Memory)
- **Trigger:** When active conversation context hits `>= 75%` of `num_ctx` (e.g. `6,144 / 8,192` tokens).
- **Rollover Pipeline:**
  1. Write a structured summary to `.17bugs/sessions/<session_id>.md` containing: *Goal, Locked Decisions, Completed Tasks, Pending Queue, Modified Files, Key Errors/Fixes, and Learned Facts*.
  2. Index the summary in **SQLite FTS5** so **every old session remains searchable forever**.
  3. Open a clean continuation session seeded with the compact summary (`< 1,000` tokens) — zero forgotten context, zero sluggishness.

---

## 4. Background Execution, Checkpoints & Resume (macOS Screen-Lock Safe)

```mermaid
flowchart LR
    Q["Persistent SQLite Task Queue"] --> W["Detached Background Worker (caffeinate -i optional)"]
    W --> C["Save Checkpoint After Every Step (step_idx, state_hash)"]
    W -->|"User sends urgent update"| I["Safe-Point Interrupt → Absorb Update → Re-plan → Continue"]
    C -->|"Sleep / Crash / Restart"| R["bugs17 resume (continues from exact last completed step)"]
```

- **Screen-Lock Behavior:** While your Mac is **screen-locked (awake)**, the detached Rust worker keeps executing jobs (proof runs, CodeGraph indexing, LoRA training). Passing `caffeinate -i` prevents idle sleep during long runs.
- **Honest Hardware Limit:** If the laptop lid is closed on battery or macOS forces deep sleep / power loss, execution pauses — **checkpointing ensures zero lost progress** and exact resume when awake.
- **Live Priority Interrupts:** If you send an update while a task is running, it is pushed to the top priority slot. At the next safe checkpoint (never mid-file-write!), the worker reads your update, updates the plan/docs, and resumes cleanly.

---

## 5. Brutal Honesty & Zero Muted Warnings / Errors
- **Brutal Honesty Mandate:** Always report the real truth — hardware limits, weak ideas, license traps, security holes, low accuracy, and bad tradeoffs. Never flatter or fake confidence.
- **Zero Swallowed Warnings or Errors:**
  - Rust: forbid silent `let _ = ...` on IO/security results; run `clippy -D warnings`.
  - Python: zero bare `except: pass`; structured tracebacks logged to `monitor.jsonl`.
  - JS/TS: zero empty `catch {}` blocks.
  - Every warning/error is **displayed visibly**, **logged with context**, and **blocks promotion** until resolved or explicitly waived with a written rationale.
