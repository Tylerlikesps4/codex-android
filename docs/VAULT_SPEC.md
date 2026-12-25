# Codex Open Vault Specification (v1.0)

Every Codex vault is an open directory of plain-text Markdown, YAML, JSON Canvas, and media assets.
The SQLite index (`.codex/index.db`) is a **disposable, rebuildable cache**—never the source of truth.

## Directory Layout

```text
<VaultRoot>/
├── .codex/
│   ├── vault.yaml               # Vault metadata, custom calendar rules, workspace preset
│   ├── schemas/                 # Editable entity schemas (*.schema.yaml)
│   ├── snapshots/               # Rolling gzipped point-in-time file snapshots
│   └── index.db                 # Rebuildable SQLite + FTS5 index (gitignored)
├── Entities/                    # Structured worldbuilding entities (Characters, Locations, etc.)
├── Manuscript/                  # *.outline.yaml narrative order + Scene .md files
├── Boards/                      # JSON Canvas (*.canvas) boards and interactive map layers
├── Notes/                       # Freeform PKM / Obsidian-compatible Markdown notes
└── Assets/                      # Optimized images (WebP/PNG/JPG) and audio memos
```

## Entity Document Format

Every entity or note is a valid Markdown file with optional YAML frontmatter (`--- ... ---`):

- `id` (string): Stable identifier (e.g. `char_aria_vance`)
- `type` (string): Archetype (`character`, `location`, `faction`, `item`, `species`, `deity`, `creature`, `scene`, `note`, or any custom schema ID)
- `schema` (string, optional): Schema filename under `.codex/schemas/`
- `name` (string): Primary display title (falls back to first `# Heading` or filename)
- `aliases` (list of strings): Alternate names resolved by `[[wikilinks]]` and unlinked mention scanning
- `tags` (list of strings): Merged with inline `#tags` from body Markdown
- `birth_date` / `death_date` / `scene_date` (Custom Calendar Date string, e.g. `3A-409-11-02` or `2026-05-14`)
- `relations` (list of typed edges): `{ target: "[[Name]]", kind: "mentor", span: "3A-402..3A-409", note: "..." }`
- `events` (list of lore milestones): `{ date: "3A-409-11-02", title: "...", scene: "[[scene-id]]" }`
- `stats` / custom fields: Arbitrary key-value pairs displayed by Sheet Mode according to the active `.schema.yaml`

## Lossless Round-Trip Contract

1. Patching a frontmatter property in **Sheet Mode** MUST preserve the Markdown body byte-for-byte.
2. Unrecognized frontmatter keys MUST be preserved as "Extra Properties" and never dropped when editing a schema.
3. All file saves MUST use atomic write-to-temp + rename semantics and optionally record a rolling snapshot before overwrite.
