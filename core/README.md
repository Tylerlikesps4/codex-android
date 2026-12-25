# `core/` — Codex Native Rust Engine & CLI

## Crates
- `codex-core`: Portable Rust library (`rlib` + `cdylib`) implementing:
  - Open vault spec, atomic writes, and rolling gzip point-in-time snapshots (`vault.rs`)
  - Lossless YAML/Markdown parser & AST-preserving frontmatter patcher (`parser.rs`)
  - Editable `.schema.yaml` archetypes & non-destructive property overlay (`schema.rs`)
  - Rebuildable SQLite + FTS5 relational & full-text index, backlinks, unlinked mentions, and task rollup (`index.rs`)
  - Custom calendar, Dual-Chronology Lore Timeline vs. Narrative Outliner, and Continuity Linter (`chronology.rs`)
  - Typed relationship web with era scrubber & Fruchterman-Reingold force-directed layout (`graph.rs`)
  - 3-way semantic YAML + Markdown paragraph merger (`merge.rs`)
  - Offline EPUB 3, Print HTML, Markdown, and Fountain screenplay compiler (`compiler.rs`)
  - Tolerant Character Story Planner 2 JSON backup importer (`importers.rs`)
  - High-level JSON API (`api.rs`) exposed to Android via 14 JNI entry points (`jni_bridge.rs`, `--features android-jni`)
- `codex-cli`: Terminal utility for running vault summaries, FTS5 search, continuity linting, lore timelines, relationship graphs, manuscript compilation, semantic merges, and large-vault benchmarks.

## Commands
```bash
cargo test --workspace
cargo build --release -p codex-core --features android-jni
cargo run --release -p codex-cli -- summary ../sample-vault
cargo run --release -p codex-cli -- lint ../sample-vault
cargo run --release -p codex-cli -- timeline ../sample-vault
cargo run --release -p codex-cli -- graph ../sample-vault --at 3A-405-06-01 --typed-only
cargo run --release -p codex-cli -- compile ../sample-vault --format epub --out /tmp/book.epub
cargo run --release -p codex-cli -- bench --count 10000
```
