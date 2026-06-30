# 🚀 Quick Start Guide - Inspect-A-File

## Prerequisites

- Rust 1.75+ (already installed: 1.95.0)
- Cargo (already installed)
- Ollama (optional, for AI features)

## Option 1: REST API (Recommended)

```bash
# Start the API server
cd C:\BSM-C\Inspect-A-File
cargo run --release --package fi-server

# In another terminal, test it:
curl http://localhost:3000/health
# Response: "ok"

# Analyze a project:
curl http://localhost:3000/api/analyze \
  -X POST \
  -H "Content-Type: application/json" \
  -d '{"paths": ["C:\\Path\\To\\YourProject"], "goal": "understand codebase"}'
```

## Option 2: CLI Tool

```bash
cd C:\BSM-C\Inspect-A-File

# Analyze a project
cargo run --release --bin fi -- analyze "C:\\Path\\To\\YourProject"

# Security scan
cargo run --release --bin fi -- security "C:\\Path\\To\\YourProject"

# Project trends
cargo run --release --bin fi -- trends "C:\\Path\\To\\YourProject"
```

## Option 3: Library Integration

```rust
use fi_analyzer::Engine;

fn main() -> anyhow::Result<()> {
    let engine = Engine::default();
    let result = engine.analyze("C:\\Path\\To\\YourProject")?;
    
    println!("Total files: {}", result.files.len());
    println!("Frameworks: {:?}", result.frameworks);
    
    Ok(())
}
```

## AI Features (Optional)

```bash
# Install Ollama from https://ollama.com
ollama pull llama3.1:8b
ollama serve

# The REST API will use it automatically
```

---

**Full documentation:** See [BUILD-COMPLETE.md](./BUILD-COMPLETE.md)
