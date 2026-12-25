# Development Setup — 17 Bugs (Offline-First)

## Verified Toolchain (Already Installed)
- **Apple M4 · 16 GB Unified RAM**
- **`rustc 1.95.0`** & **`cargo`** (`/Users/bugs/.cargo/bin/rustc`)
- **`Python 3.13.12`** & **`uv`** (`/Users/bugs/.local/bin/uv`)

## Optional Local LLM Setup (When Ready)
```bash
# Install Ollama for local GGUF inference on Apple Silicon Metal
brew install ollama
ollama serve

# Recommended single active model for 16 GB M4:
ollama pull qwen2.5-coder:7b

# Build the custom `17bugs` model persona:
ollama create 17bugs -f models/Modelfile.17bugs
```

## Optional MLX-LM Fine-Tuning Setup (M5)
```bash
# Isolated environment managed by uv
cd ml
uv sync
uv run --with mlx-lm python3 training/train_lora.py --dry-run
```

## 100% Offline Operation
Once Rust crates (`cargo fetch`), Python wheels (`uv sync`), and local model weights are cached, disable Wi-Fi at any time — **17 Bugs** operates with zero internet requests.
