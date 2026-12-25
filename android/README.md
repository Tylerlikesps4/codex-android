# `android/` — Native Kotlin + Jetpack Compose Android App

## Highlights
- **Kotlin 2.1 + Jetpack Compose + Material 3 Adaptive** (zero WebView/Electron startup tax).
- **Deep Rust JNI Integration (`data/CodexNativeBridge.kt` & `data/VaultRepository.kt`):**
  - Seeds *The Glass Citadel* plain-text Markdown vault on disk under `filesDir/vaults/` on first launch.
  - Wired to 14 native Rust JNI entry points in `libcodex_core.so`: SQLite+FTS5 rebuild & BM25 snippet search, atomic save with rolling gzip snapshots, lossless YAML property patching, linked backlinks + one-tap unlinked mentions linking, vault-wide task rollup, `.schema.yaml` persistence, Continuity Linter & Dual Lore Timeline, Rust force-directed Relationship Web with Era Scrubber, offline EPUB 3 / Markdown / Fountain / Print HTML manuscript compiler, 3-way semantic merge, and tolerant CSP2 JSON backup import.
  - Retains a pure-Kotlin fallback for JVM previews and tests when `.so` is not bundled.
- **Theme System (`ui/theme/Theme.kt`):** Material You Dynamic Color, Daylight, Midnight, AMOLED Black, and Sepia Paper palettes with WCAG AA/AAA contrast.
- **Adaptive Shell (`ui/CodexAppShell.kt`):** Thumb-first bottom navigation on phones, `NavigationRail` on foldables/tablets/DeX, FTS5 Quick Switcher, Lore Peek bottom sheet, and Android Share Sheet Quick Capture.
