# CodeGraph Auto-Indexing, Version Memory & Local Image Generator — 17 Bugs

## 1. CodeGraph-Style AST Knowledge Graph & Auto-Indexing (`crates/bugs17-graph`)

Offline structural intelligence built directly in **Rust** using **Tree-sitter** + **SQLite** (`.17bugs/codegraph.db`):

### Capabilities
- **Incremental Auto-Indexing:** Watches workspace files (or runs on command/pre-patch). Computes SHA-256 per file; **only re-parses modified files** — zero wasted CPU.
- **Multi-Language AST Parsing:** Rust, Python, TypeScript/JavaScript, HTML/CSS (portable cross-platform via Tree-sitter grammars).
- **Graph Relations Stored:**
  - `symbols` (`id`, `file`, `name`, `kind`: fn/struct/class/trait/component, `start_line`, `end_line`, `sig_hash`)
  - `edges` (`from_symbol`, `to_symbol`, `relation`: calls / imports / implements / renders)
  - `files` (`path`, `sha256`, `lang`, `indexed_at`)
- **Pre-Patch Impact Analysis (`bugs17 impact <symbol>`):** Traces all callers, callees, and transitive blast radius **before** any edit is applied.
- **Context Injection:** Feeds only the exact minimal symbol neighborhood into the `14B` LLM context (faster, lower RAM, far fewer hallucinations).

---

## 2. Versioned Code & Design Memory (`bugs17-store`)

Remembers **every version** of specs, code files, UI tokens, Devil Council audits, and proof receipts offline:
- **Content-Addressed Snapshots:** Every change stores a SHA-256 snapshot in `.17bugs/objects/` linked to a monotonically versioned timeline (`v1`, `v2`, `v3`…) and optional Git commit hash.
- **Version Diff & Why Recall (`bugs17 history <target>` / `bugs17 diff v2 v3`):**
  - Shows exact code/spec diff **plus** the linked *Why / ADR rationale*, Devil Council verdict, and Proof Gate exit code for each version.
- **Instant Time-Travel Restore:** Revert any single file, design token set, or full workspace snapshot cleanly with one command.
- **Cross-Project Pattern Recall:** Remembers *how* a bug was solved in v2 so it can remind the **user's brain** (and the LLM) when the same pattern reappears months later.

---

## 3. Offline Local Image Generator (`ml/media/`)

100% air-gapped local image generation for UI/UX mockups, hero artwork, icons, and textures — **zero cloud image APIs**.

### Apple M4 · 16 GB RAM Safe Strategy
| Backend | Platform | Model Option | RAM Usage | Notes |
| :--- | :--- | :--- | :---: | :--- |
| **`mflux` (MLX)** | macOS Apple Silicon (primary) | `FLUX.1-schnell` 4-bit / `SDXL-Turbo` | `~6–9 GB` | Fast local Metal generation |
| **`diffusers` (MPS / CPU)** | Cross-platform fallback (Linux/Win/Mac) | Compact quantized SD model | `~5–8 GB` | Portable backup backend |

### Mandatory Memory-Swap Rule (Zero OOM on 16 GB)
```mermaid
sequenceDiagram
    participant R as Rust Core
    participant L as LLM Engine (14B)
    participant I as Image Gen (mflux)
    R->>L: Pause & unload weights from RAM
    R->>I: Load quantized image model + generate asset (fixed seed)
    I-->>R: Save PNG/WebP + SHA-256 + prompt metadata
    R->>I: Unload image model from RAM
    R->>L: Resume LLM when next needed
```
- Stores prompt, `seed`, dimensions, model hash, and output SHA-256 in SQLite so generated visuals are **versioned and reproducible** alongside the UI design.
