# Language Support, Offline Spell Auto-Correct & Personal Intent Engine — 17 Bugs

> Designed so **`17 Bugs`** takes the extra time to **genuinely understand what you mean** — never rushing, never guessing blindly, and **learning your own typing/spelling patterns locally and privately**.

---

## 1. Supported Languages

### A. Human Languages (UTF-8 Offline)
- **Primary:** **English** (technical & conversational)
- **Strong Multilingual Support (via `Qwen2.5-Coder` + `Qwen3` tokenizer):** **Hindi**, **Gujarati**, **Hinglish** (mixed Hindi/Gujarati + English in Latin script), and other major UTF-8 languages.
- **Safety Rule:** Prompts are never silently mistranslated; when a mixed-language prompt is detected, `17 Bugs` restates the parsed intent in clear English (or your chosen response language) for quick confirmation.

### B. Programming, Markup & Data Languages
| Tier | Languages | Capabilities |
| :--- | :--- | :--- |
| **Tier 1 (Full AST + CodeGraph + Proof)** | **Rust**, **Python**, **TypeScript / JavaScript**, **HTML / CSS** | CodeGraph auto-index, 10-lens Council, proof gates, LoRA training |
| **Tier 2 (Full Support + Linting)** | **SQL (SQLite / Postgres)**, **Markdown (`.md`)**, **JSON / TOML / YAML**, **Shell (`bash`/`zsh`)**, **GBNF** | Schema/lint checks, doc verification, safe command rules |
| **Tier 3 (Extensible via Tree-sitter)** | **Go**, **Swift**, **Java / Kotlin**, **C / C++**, **Dart** | Added modularly via grammar plugins as needed |

---

## 2. Offline Spell Auto-Correct (Protects Code Identifiers)

Runs **100% offline in Rust** (`crates/bugs17-core/src/intent.rs`) before calling the LLM:
1. **Code & Path Shield:** Automatically skips text inside backticks (`` `code` ``), fenced blocks, file paths (`/Users/...`), URLs, CLI flags (`--dry-run`), and exact symbols indexed in `codegraph.db`.
2. **Layer 1 — Personal User Lexicon (Highest Priority):** Checks your own confirmed local typo map first (e.g., `desing → design`, `determisitice → deterministic`, `odegaprh → CodeGraph`).
3. **Layer 2 — Offline Dictionary + Damerau-Levenshtein Fuzzy Match:** Catches transpositions (`teh → the`), missing letters (`lanuge → language`), extra letters, and phonetic mistakes using a compact embedded tech + English word list (`< 2 MB` RAM).
4. **Never Silently Corrupt:** Shows the normalized interpretation when confidence is below `0.90` instead of mutating your words behind your back.

---

## 3. Learning Your Common Mistakes Privately (Local Personal Lexicon)

Stored inside `.17bugs/ledger.db` table `user_lexicon`:
```sql
CREATE TABLE user_lexicon (
    raw_token      TEXT PRIMARY KEY,
    corrected_term TEXT NOT NULL,
    context_hint   TEXT,
    hit_count      INTEGER NOT NULL DEFAULT 1,
    confirmed      INTEGER NOT NULL DEFAULT 0,
    updated_at     TEXT NOT NULL
);
```
- **Only learns on confirmation:** When you confirm *"Yes, I meant `CodeGraph`"*, `confirmed = 1` and `hit_count` increments.
- **100% private & local:** Your spelling patterns **never leave your Mac** and are never shared with external datasets.
- **Resettable / Editable anytime:** `bugs17 lexicon list`, `add`, `remove`.

---

## 4. "Take Time to Understand" — 4-Step Slow-Think Intent Pipeline

```mermaid
flowchart LR
    R["Raw User Prompt"] --> S["1. Shield Code/Paths + Offline Spell & Lexicon Normalize"]
    S --> I["2. Parse Intent + Compute Confidence (0.0–1.0)"]
    I --> C{"Confidence >= 0.90 & Unambiguous?"}
    C -->|"No (Take Time!)"| Q["3. Restate Understanding + Ask User to Confirm"]
    Q -->|"User confirms/fixes"| L["4. Update Personal Lexicon + Proceed"]
    C -->|"Yes"| E["Proceed to CodeGraph + Council + Proof Gate"]
```

- **Explicit Restatement:** Before heavy tasks, shows a crisp 1–3 line summary:
  - *"I understood: [goal], [constraints], [files/languages]."*
- **Zero-Rush Rule:** Taking 5 extra seconds to confirm intent prevents 30 minutes of building the wrong thing.
