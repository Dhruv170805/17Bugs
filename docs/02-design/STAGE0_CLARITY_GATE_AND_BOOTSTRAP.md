# Stage 0: Mutual 80%+ Clarity Gate, Live Docs & Repo Hygiene First — 17 Bugs

> **Hard Pre-Code Gate:** Before **`17 Bugs`** writes a single line of application code on *any* project, it must complete **Stage 0** in order: **(1) Ask → (2) Live `.md` Docs → (3) `>= 80%` Mutual Clarity Sign-Off → (4) `.gitignore` + Repo Hygiene First**.

---

## 1. The Mutual `>= 80%` Clarity Score Rubric (Deterministic)

Every project starts at `0%` and earns points only when requirements are **explicitly answered and confirmed by both `17 Bugs` and the user**:

| Bucket | Weight | Required to Earn Points |
| :--- | :---: | :--- |
| **Problem, Goal & Non-Goals** | `20%` | Clear problem statement, success metric, and explicit scope rejections |
| **Users, Platform & Languages** | `15%` | Target OS/device, human & coding languages, primary UI (CLI/TUI/Web/Mobile) |
| **Architecture & Data Schema** | `15%` | Core modules, storage format, offline/network posture, dependencies |
| **Security, Privacy & Permissions** | `20%` | File/shell sandbox rules, auth/secrets policy, backup/encryption choice |
| **Testing & Proof Gates** | `15%` | Exit-`0` verification commands, acceptance criteria, edge-case scenarios |
| **Timeline, Pace & Rollback** | `15%` | Milestones/day-wise plan, rollback strategy, user sign-off |

- **`< 80%`:** Coding is **BLOCKED**. `17 Bugs` asks the next focused batch of 3–4 questions.
- **`>= 80%` + User explicit `"confirm"`:** Unlocks **Repo Hygiene Bootstrap → Milestone 1 Coding**.

---

## 2. Live Markdown Documentation During Q&A
As the user answers each question batch, **`17 Bugs` immediately writes/updates** the project's `.md` files (never waiting until the end):
1. `docs/01-planning/OPEN_QUESTIONS_AND_DECISIONS.md` (flips `OPEN → LOCKED`)
2. `docs/01-planning/REQUIREMENTS.md` & `FEATURES.md`
3. `docs/01-planning/DAY_WISE_EXECUTION_PLAN.md` (tailored to user's daily pace)
4. `docs/07-decisions/NNNN-*.md` (ADR for every major trade-off)
5. `CHANGELOG.md` & `TODO.md`
6. Runs `MD-001`–`MD-010` deterministic doc check (`0` broken links, `0` secrets, single H1).

---

## 3. Repo Hygiene First (Mandatory Before Line 1 of Code)
Before generating any source file, **`17 Bugs`** creates and verifies:
- `.gitignore` (excludes `.env`, `.env.*`, secrets/keys, `node_modules/`, `target/`, `.venv/`, `__pycache__/`, `.17bugs/`, `.DS_Store`, `*.log`)
- `.env.example` (documents every config variable with safe non-secret defaults)
- `docs/01-planning/` through `docs/07-decisions/` skeleton
- `README.md`, `CHANGELOG.md`, `TODO.md`
- Suggested initial conventional commit message (manual review only — `D31`)
