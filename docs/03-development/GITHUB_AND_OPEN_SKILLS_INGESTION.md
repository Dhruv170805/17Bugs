# GitHub & Open Skills Ingestion Pipeline — 17 Bugs

> **Yes, you can connect to GitHub and pull open skills/repos to feed & train `17 Bugs` — safely, legally, and while keeping the `17 Bugs` runtime binary 100% air-gapped (`D13`).**

---

## 1. Strict Separation: Sync Tool (Online Once) vs Runtime (100% Air-Gapped)
- The **`17 Bugs` core binary** (`bugs17`) contains **zero cloud/GitHub networking code** (`D13`).
- A separate, manual prep script (`ml/training/sync_sources.py`) runs **only when you explicitly connect online** to fetch allowlisted sources into `.17bugs/staging/`.
- Once ingested, disconnect Wi-Fi — **everything runs 100% offline forever**.

---

## 2. Why We Do NOT "Download Everything Blindly"
1. **License Safety (`D11`):** Only ingest sources with an explicit permissive license (`MIT`, `Apache-2.0`, `BSD-2/3`, `ISC`, `CC-BY-4.0`, `CC0`). Skip GPL, proprietary, and unlicensed repos.
2. **Prompt-Injection & Malware Defense (`devil-security`):** Third-party skills can hide destructive commands (`curl | sh`, `rm -rf`, hidden prompt overrides). Every file passes a strict scanner before entering FTS5 or training JSONL.
3. **Quality Over Volume:** Dumping 100,000 random files *degrades* a 3B–7B LoRA model. **500–5,000 clean, verified examples** dramatically outperform uncurated scrapes.
4. **Disk & M4 RAM Safety:** Shallow clones (`--depth 1`), skip binaries/media/vendor dirs (`node_modules`, `target/`, `.git`), and deduplicate by SHA-256.

---

## 3. Two-Destination Feeding Strategy (Smart Split)

| Source Type | Where It Goes | Why |
| :--- | :--- | :--- |
| **Open Skills & Docs** (`SKILL.md`, Rust Book, OWASP, WCAG, MDN, ADRs) | **SQLite FTS5 Knowledge Base** | Instant offline recall, zero retraining cost, zero hallucinated rules |
| **Verified Code + Tests** (repos whose tests pass `exit 0` + `devil-council` `APPROVED`) | **`train.jsonl` / `valid.jsonl`** (`mlx-lm` 4-bit LoRA) | Actually improves model weights without poisoning |
| **Your Own GitHub Repos** (read-only clone, secrets stripped) | **Both FTS5 + LoRA Dataset** | Highest-value personalized data for `17 Bugs` |

---

## 4. Safe 6-Gate Ingestion Pipeline (`sync_sources.py`)

```mermaid
flowchart LR
    A["Allowlisted GitHub Repos / Open Skills (--depth 1)"] --> B["Gate 1: SPDX License Check"]
    B --> C["Gate 2: Secret & .env Strip"]
    C --> D["Gate 3: Malware & Prompt-Injection Scan"]
    D --> E["Gate 4: SHA-256 Dedupe & Quality Filter"]
    E -->|"Skills & Docs"| F["SQLite FTS5 Index"]
    E -->|"Code + Test Exit 0"| G["train.jsonl / valid.jsonl (80/20 seed=42)"]
    G --> H["mlx-lm 4-bit LoRA (M4 16GB)"]
    H --> I["Frozen Eval Promote Gate"]
```

## 5. Curated Allowlist Format (`ml/training/sources.toml`)
```toml
[[sources]]
name = "my-own-repos"
kind = "git"
url = "https://github.com/<your-user>/<your-repo>.git"
license = "PRIVATE_OWNED"
destination = "both"

[[sources]]
name = "open-skills-allowlist"
kind = "git"
url = "https://github.com/<owner>/<permissive-skills-repo>.git"
license = "MIT"
destination = "fts5_only"
```

> [!CAUTION]
> Never feed unreviewed third-party `SKILL.md` files directly into LoRA weights. Always index them in **FTS5** first and inspect/approve any example before promoting it to `train.jsonl`.
