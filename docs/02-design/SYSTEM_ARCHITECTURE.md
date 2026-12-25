# System Architecture — 17 Bugs

## 1. Hybrid Three-Layer Architecture
**17 Bugs** strictly separates **deterministic enforcement** (Rust), **probabilistic inference & learning** (Python), and **output shape contracts** (LLM grammars).

```mermaid
flowchart TB
    UI["Local Workbench UI / CLI (bugs17)"]
    subgraph RUST["Rust Deterministic Core (Zero-GC, #![forbid(unsafe_code)])"]
        API["Loopback API (127.0.0.1:7170)"]
        COUNCIL["10-Lens Devil Council"]
        SANDBOX["Path Sandbox & Diff Engine"]
        PROOF["Allowlisted Proof Runner"]
        STORE["SQLite WAL + FTS5 + SHA-256 Store"]
        DEPLOY["Deploy / Rollback & Telemetry"]
    end
    subgraph PY["Python AI & Self-Learning Layer (3.13 + uv)"]
        BRIDGE["Inference Bridge (Ollama / MLX / Fallback)"]
        DESIGN["UI/UX WCAG & HIG Auditor"]
        TRAIN["MLX-LM 4-bit LoRA Trainer"]
        EVAL["Regression Eval & Promoter"]
    end
    subgraph LLM["LLM Language & Grammar Layer"]
        MODEL["Modelfile.17bugs (temp=0, top_k=1, seed=42)"]
        GBNF["GBNF / JSON Schema Grammars"]
    end

    UI --> API
    API --> COUNCIL
    API --> SANDBOX
    API --> PROOF
    API --> DEPLOY
    COUNCIL --> STORE
    PROOF --> STORE
    API -->|"Typed JSON over stdin/loopback"| BRIDGE
    BRIDGE --> MODEL
    MODEL --> GBNF
    API --> DESIGN
    STORE -->|"Exit-0 + APPROVED only"| TRAIN
    TRAIN --> EVAL
    EVAL -->|"Promoted adapter only"| BRIDGE
```

---

## 2. Deterministic 7-Stage Execution Flow

```mermaid
sequenceDiagram
    participant U as User
    participant R as Rust Core
    participant S as SQLite FTS5
    participant P as Python ML + LLM
    participant G as Proof Gate

    U->>R: Submit Problem Statement
    R->>S: Recall top-K verified exit-0 patterns
    S-->>R: Recalled patterns (hash-pinned)
    R->>P: Generate Spec + Design + Patch (temp=0, seed=42, GBNF)
    P-->>R: Schema-validated structured output
    R->>R: Run 10-Lens Devil Council
    alt Council BLOCKED
        R-->>U: Return blocking findings + remediation steps
    else Council APPROVED
        R->>R: Snapshot workspace + apply patch inside sandbox
        R->>G: Run allowlisted checks (cargo/pytest/ruff/tsc)
        alt Exit != 0 (bounded repair <= 3 tries)
            G-->>P: Feed stderr tail to Repair Mode
            P-->>R: Candidate fix patch
        else Exit == 0
            G-->>R: SHA-256 proof receipt
            R->>S: Store verified trace (deduped)
            R-->>U: Ready to stage deploy manifest
        end
    end
```

---

## 3. Why Rust + Python + LLM (Role Boundaries)

| Layer | Owns | Never Owns |
| :--- | :--- | :--- |
| **Rust Core** | Truth, security boundaries, file mutations, SHA-256 hashing, council verdicts, process execution, SQLite ledger, deploy swaps, rollback | Direct PyTorch/MLX tensor training |
| **Python AI** | Inference adapters, LoRA fine-tuning, dataset curation, eval harnesses, WCAG/color math audits | Direct arbitrary file writes or shell execution bypassing Rust sandbox |
| **LLM Grammars** | `Modelfile.17bugs`, system prompts, JSON/GBNF grammars | Policy enforcement (always verified externally by Rust) |
