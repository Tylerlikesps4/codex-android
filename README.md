# Codex — Native Android Knowledge Graph, Worldbuilder & Story Studio

**Codex** unifies the plain-text Markdown knowledge graph of **Obsidian** with the structured worldbuilding, custom templates, and timelines of **Character Story Planner 2**—engineered natively for Android with **Kotlin + Jetpack Compose + Material 3** on top of a high-performance **Rust (`codex-core`)** engine and rebuildable **SQLite + FTS5** index.

## Architecture

| Module | Path | Responsibility |
| :--- | :--- | :--- |
| **Vault Spec** | `docs/VAULT_SPEC.md` | Open Markdown + YAML frontmatter + `.schema.yaml` + `.outline.yaml` specification |
| **Core Engine** | `core/codex-core/` | Rust engine: lossless MD/YAML parser & patcher, SQLite+FTS5 index, custom calendar & dual chronology, continuity linter, typed relationship graph, 3-way semantic merger, EPUB 3/Markdown/Fountain compiler, Obsidian & CSP2 importers, JNI bridge |
| **CLI & Benchmarks** | `core/codex-cli/` | Command-line tool for vault indexing, search, continuity linting, semantic merging, EPUB compilation, and 10k-file ARM64 performance benchmarks |
| **Android App** | `android/` | Native Kotlin 2.x + Jetpack Compose + Material 3 Adaptive app (Phone, Foldable, Tablet, DeX) |
| **Demo Vault** | `sample-vault/` | Ready-to-run story & worldbuilding vault (*The Glass Citadel*) |

## Quick Start

### 1. Run Core Engine Tests & Benchmarks (Rust)
```bash
cd core
cargo test --workspace
cargo run --release -p codex-cli -- summary ../sample-vault
cargo run --release -p codex-cli -- lint ../sample-vault
cargo run --release -p codex-cli -- compile ../sample-vault --format epub --out /tmp/glass-citadel.epub
cargo run --release -p codex-cli -- bench --count 10000
```

### 2. Build Android App
```bash
cd android
./gradlew :app:assembleDebug
```
To compile `libcodex_core.so` for Android ARM64 (`arm64-v8a`), see `.github/workflows/build.yml`.
