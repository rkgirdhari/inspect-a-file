🔍 File Inspector

Quick Start
===

Prerequisites
---

- **Rust**: rustup install stable
- **Node.js**: v18+ (LTS)
- **pnpm**: npm install -g pnpm
- **Ollama**: https://ollama.ai (optional)

Setup
---

1. Install dependencies:

   ```bash
   pnpm install
   cargo build --release
   ```

2. Run in development mode:

   ```bash
   cd apps/desktop
   pnpm tauri dev
   ```

3. Or build release binary:

   ```bash
   pnpm tauri build
   ```

Usage
---

1. Launch File Inspector
2. Hold Ctrl+Shift and drag over files/folders
3. Release to see instant analysis

For AI features, ensure Ollama is running:

```bash
ollama pull llama3.1:8b
ollama serve
```

Default connection: `http://localhost:11434`
