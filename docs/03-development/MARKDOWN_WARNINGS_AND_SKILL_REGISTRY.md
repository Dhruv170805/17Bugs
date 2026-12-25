# Markdown Rules, Warnings & Inherited Skill Registry — 17 Bugs

> Integrates **Markdown documentation linting/warnings** and the **user's own engineering skill packs** directly into the **`17 Bugs`** local model, `devil-council`, and `bugs17-proof` pipeline.

---

## 1. Markdown Quality & Warning Rules (`devil-docs` + `bugs17-proof`)

Every `.md` file generated or edited by **`17 Bugs`** must pass these deterministic checks with **zero warnings**:

| Rule ID | Check | Severity | How Verified |
| :--- | :--- | :---: | :--- |
| **MD-001** | Single H1 (`# Title`) per document; never skip heading levels (`H1 → H3`) | `ERROR` | Rust AST markdown checker |
| **MD-002** | Zero broken relative file links (`[label](path.md)`) | `ERROR` | Path existence verifier |
| **MD-003** | Zero empty documents, placeholder text (`TODO: fill`, `Lorem Ipsum`), or stub sections | `ERROR` | Regex/AST gate |
| **MD-004** | Valid fenced code blocks with explicit language tags (`rust`, `python`, `bash`, `mermaid`, `json`) | `WARN` | Markdown parser check |
| **MD-005** | Valid Mermaid syntax (quote labels containing `( ) [ ]`, supported diagram types only) | `ERROR` | Diagram lint check |
| **MD-006** | Consistent Markdown table column counts and clean separator rows | `WARN` | Table parser check |
| **MD-007** | Zero accidental secrets, API keys, passwords, or `.env` values inside docs | `ERROR` | Pre-write secret scanner |
| **MD-008** | Escape literal `$` in prose (`\$100`) or wrap in backticks so KaTeX doesn't misrender math | `WARN` | Regex check |
| **MD-009** | Keep **4-phase doc sync**: update `CHANGELOG.md`, `TODO.md`, and ADRs (`docs/07-decisions/`) when code/decisions change | `WARN` | Council checklist |
| **MD-010** | Respect honest engineering callouts (`> [!NOTE]`, `> [!WARNING]`, `> [!CAUTION]`) — never nest consecutive alerts | `WARN` | Alert structure check |

---

## 2. Registered User Skill Packs (`models/skills/`)

These skills installed in your environment are **mapped into `17 Bugs`** as offline, local, permissive prompt/rule packs loaded by context (never all dumped at once — keeps M4 16 GB context lean!):

| Skill Pack | Origin | What It Gives `17 Bugs` | Loaded In Stage |
| :--- | :--- | :--- | :--- |
| **`devil-review-council`** | User skill | 10-lens deterministic audit, rejection rules, first-pass code discipline | Stage 3 (`Council`) & 5 (`Proof`) |
| **`apple-look` + `apple-motion`** | User plugin | Apple HIG layout, 8pt/4pt grid, Dynamic Type, springs, 0ms press, `prefers-reduced-motion` | Stage 2 (`UI/UX`) & 4 (`Code`) |
| **`ui-ux-pro-max` + `ui-visual-craft`** | User plugin/skill | 60-30-10 color rule, 3 surface layers, WCAG AA, zero AI clutter, typography scale | Stage 2 (`UI/UX`) |
| **`codegraph-intelligence`** | User plugin | AST indexing, symbol search, callers/callees, pre-refactor blast-radius impact | Stage 1, 3 & 4 |
| **`project-docs-standard`** | User plugin | Full 4-phase docs lifecycle + ADR (`Context / Options / Decision / Consequences`) | Stage 1, 6 & 7 |
| **`git-commit-pro`** | User plugin | Conventional commits, branch naming, secret scanning, PR checklists | Stage 6 (`Deploy`) |
| **`global-standards` (22-pt + 350 rules)** | User plugin | Production web checklist, SOLID/DRY, strict typing, anti-generic UI rules | All stages (indexed in FTS5) |
| **`seo-*` (Technical/Schema/A11y/Perf)** | User plugin | Meta/OG/Twitter tags, XML sitemap, Schema.org JSON-LD, CWV, heading outline | Stage 2 & 5 (Web projects) |
| **`web-excellence-audit`** | User skill | Precision QA checks across HTML/CSS, UI, UX, Design, Coding, SE & QA | Stage 5 (`Proof`) |
| **`cv-profile-sync`** | User plugin | Optional accomplishment & metrics logging for your local developer profile | Stage 7 (`Monitor`) |

### Smart Context-Budget Loader Rule (Apple M4 16 GB)
- Never inject all skill packs into one prompt.
- **Rust core selects only the 2–3 relevant skill packs** for the active stage + project type (e.g., `rust-cli` loads `devil-review-council` + `codegraph-intelligence`; `web-ui` adds `apple-look` + `ui-ux-pro-max` + `seo-technical`).
- All skill packs are stored offline as clean Markdown under `models/skills/` and indexed in **SQLite FTS5** for instant local retrieval.
