use crate::error::Result;
use crate::model::{EntitySummary, ParsedDocument, VaultStats};
use crate::parser::parse_document;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacklinkHit {
    pub source_id: String,
    pub source_name: String,
    pub source_path: String,
    pub line: usize,
    pub context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnlinkedMention {
    pub source_id: String,
    pub source_name: String,
    pub source_path: String,
    pub matched_term: String,
    pub line: usize,
    pub context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultTask {
    pub entity_id: String,
    pub entity_name: String,
    pub rel_path: String,
    pub line: usize,
    pub text: String,
    pub done: bool,
}

/// Rebuildable SQLite + FTS5 relational index over a plain-text Codex vault.
pub struct VaultIndex {
    vault_root: PathBuf,
    conn: Connection,
}

impl VaultIndex {
    /// Opens or creates `.codex/index.db` inside `vault_root`.
    pub fn open(vault_root: &Path) -> Result<Self> {
        let dot_dir = vault_root.join(".codex");
        fs::create_dir_all(&dot_dir)?;
        let db_path = dot_dir.join("index.db");
        let conn = Connection::open(db_path)?;
        let idx = Self {
            vault_root: vault_root.to_path_buf(),
            conn,
        };
        idx.init_schema()?;
        Ok(idx)
    }

    /// Opens an in-memory index (useful for tests & ephemeral benchmarks).
    pub fn open_in_memory(vault_root: &Path) -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let idx = Self {
            vault_root: vault_root.to_path_buf(),
            conn,
        };
        idx.init_schema()?;
        Ok(idx)
    }

    pub fn vault_root(&self) -> &Path {
        &self.vault_root
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA temp_store = MEMORY;

            CREATE TABLE IF NOT EXISTS entities (
                id TEXT PRIMARY KEY,
                rel_path TEXT UNIQUE NOT NULL,
                entity_type TEXT NOT NULL,
                schema_name TEXT,
                name TEXT NOT NULL,
                aliases_json TEXT NOT NULL,
                avatar TEXT,
                status TEXT,
                tags_json TEXT NOT NULL,
                birth_date TEXT,
                death_date TEXT,
                scene_date TEXT,
                pov TEXT,
                word_count INTEGER NOT NULL,
                properties_json TEXT NOT NULL,
                body TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS links (
                source_id TEXT NOT NULL,
                target_raw TEXT NOT NULL,
                heading TEXT,
                alias TEXT,
                line INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS relations (
                source_id TEXT NOT NULL,
                target_raw TEXT NOT NULL,
                kind TEXT NOT NULL,
                span TEXT,
                note TEXT
            );

            CREATE TABLE IF NOT EXISTS events (
                entity_id TEXT NOT NULL,
                event_date TEXT NOT NULL,
                title TEXT NOT NULL,
                scene TEXT,
                track TEXT
            );

            CREATE TABLE IF NOT EXISTS tasks (
                entity_id TEXT NOT NULL,
                line INTEGER NOT NULL,
                text TEXT NOT NULL,
                done INTEGER NOT NULL
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS entities_fts USING fts5(
                id UNINDEXED,
                name,
                aliases,
                tags,
                body,
                tokenize = 'unicode61'
            );

            CREATE INDEX IF NOT EXISTS idx_entities_type ON entities(entity_type);
            CREATE INDEX IF NOT EXISTS idx_entities_name ON entities(name COLLATE NOCASE);
            CREATE INDEX IF NOT EXISTS idx_links_source ON links(source_id);
            CREATE INDEX IF NOT EXISTS idx_links_target ON links(target_raw COLLATE NOCASE);
            CREATE INDEX IF NOT EXISTS idx_rel_source ON relations(source_id);
            "#,
        )?;
        Ok(())
    }

    /// Deterministically rebuilds the entire SQLite + FTS5 index from Markdown files on disk.
    pub fn rebuild_all(&mut self) -> Result<usize> {
        let mut docs = Vec::new();
        for entry in WalkDir::new(&self.vault_root)
            .into_iter()
            .filter_entry(|e| {
                let name = e.file_name().to_string_lossy();
                !(e.depth() > 0 && (name.starts_with('.') || name == "node_modules"))
            })
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                if let Some(ext) = entry.path().extension().and_then(|s| s.to_str()) {
                    if ext.eq_ignore_ascii_case("md") {
                        let rel = entry
                            .path()
                            .strip_prefix(&self.vault_root)
                            .unwrap_or(entry.path())
                            .to_string_lossy()
                            .replace('\\', "/");
                        let content = fs::read_to_string(entry.path())?;
                        if let Ok(doc) = parse_document(&rel, &content) {
                            docs.push(doc);
                        }
                    }
                }
            }
        }

        let tx = self.conn.transaction()?;
        tx.execute_batch(
            "DELETE FROM entities; DELETE FROM links; DELETE FROM relations; DELETE FROM events; DELETE FROM tasks; DELETE FROM entities_fts;",
        )?;

        let count = docs.len();
        for doc in &docs {
            insert_doc_tx(&tx, doc)?;
        }
        tx.commit()?;
        Ok(count)
    }

    /// Incrementally updates a single document in the index (< 10ms target).
    pub fn index_document(&mut self, doc: &ParsedDocument) -> Result<()> {
        let tx = self.conn.transaction()?;
        delete_doc_tx(&tx, &doc.id, &doc.rel_path)?;
        insert_doc_tx(&tx, doc)?;
        tx.commit()?;
        Ok(())
    }

    /// Fast full-text + prefix Quick-Switcher search powered by FTS5.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<EntitySummary>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return self.list_entities(None, limit);
        }

        let fts_query = build_fts_query(trimmed);
        let mut stmt = self.conn.prepare(
            r#"
            SELECT e.id, e.rel_path, e.entity_type, e.name, e.avatar, e.status,
                   e.word_count, e.tags_json,
                   snippet(entities_fts, 4, '[', ']', '…', 14) as snip
            FROM entities_fts
            JOIN entities e ON e.id = entities_fts.id
            WHERE entities_fts MATCH ?1
            ORDER BY bm25(entities_fts, 0.0, 6.0, 4.0, 3.0, 1.0)
            LIMIT ?2
            "#,
        )?;

        let rows = stmt.query_map(params![fts_query, limit as i64], |r| {
            let tags_json: String = r.get(7)?;
            Ok(EntitySummary {
                id: r.get(0)?,
                rel_path: r.get(1)?,
                entity_type: r.get(2)?,
                name: r.get(3)?,
                avatar: r.get(4)?,
                status: r.get(5)?,
                word_count: r.get::<_, i64>(6)? as usize,
                tags: serde_json::from_str(&tags_json).unwrap_or_default(),
                snippet: r.get(8)?,
            })
        })?;

        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn list_entities(&self, entity_type: Option<&str>, limit: usize) -> Result<Vec<EntitySummary>> {
        let mut out = Vec::new();
        if let Some(et) = entity_type {
            let mut stmt = self.conn.prepare(
                "SELECT id, rel_path, entity_type, name, avatar, status, word_count, tags_json FROM entities WHERE entity_type = ?1 ORDER BY name COLLATE NOCASE LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![et, limit as i64], row_to_summary)?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT id, rel_path, entity_type, name, avatar, status, word_count, tags_json FROM entities ORDER BY name COLLATE NOCASE LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit as i64], row_to_summary)?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    pub fn load_all_documents(&self) -> Result<Vec<ParsedDocument>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, rel_path, entity_type, schema_name, name, aliases_json, avatar, status, tags_json, birth_date, death_date, scene_date, pov, word_count, properties_json, body FROM entities",
        )?;

        let mut docs = Vec::new();
        let rows = stmt.query_map([], |r| {
            let id: String = r.get(0)?;
            let aliases_json: String = r.get(5)?;
            let tags_json: String = r.get(8)?;
            let props_json: String = r.get(14)?;
            Ok(ParsedDocument {
                id,
                rel_path: r.get(1)?,
                entity_type: r.get(2)?,
                schema: r.get(3)?,
                name: r.get(4)?,
                aliases: serde_json::from_str(&aliases_json).unwrap_or_default(),
                avatar: r.get(6)?,
                status: r.get(7)?,
                tags: serde_json::from_str(&tags_json).unwrap_or_default(),
                birth_date: r.get(9)?,
                death_date: r.get(10)?,
                scene_date: r.get(11)?,
                pov: r.get(12)?,
                relations: Vec::new(),
                events: Vec::new(),
                wikilinks: Vec::new(),
                tasks: Vec::new(),
                word_count: r.get::<_, i64>(13)? as usize,
                properties: serde_json::from_str(&props_json).unwrap_or_default(),
                raw_frontmatter: None,
                body: r.get(15)?,
            })
        })?;

        for row in rows {
            docs.push(row?);
        }

        // Hydrate relations, events, links, tasks in bulk.
        let mut by_id: HashMap<String, usize> = docs
            .iter()
            .enumerate()
            .map(|(i, d)| (d.id.clone(), i))
            .collect();

        {
            let mut stmt = self
                .conn
                .prepare("SELECT source_id, target_raw, kind, span, note FROM relations")?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    crate::model::TypedRelation {
                        target: r.get(1)?,
                        kind: r.get(2)?,
                        span: r.get(3)?,
                        note: r.get(4)?,
                    },
                ))
            })?;
            for row in rows {
                let (src, rel) = row?;
                if let Some(&idx) = by_id.get(&src) {
                    docs[idx].relations.push(rel);
                }
            }
        }

        {
            let mut stmt = self
                .conn
                .prepare("SELECT entity_id, event_date, title, scene, track FROM events")?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    crate::model::EntityEvent {
                        date: r.get(1)?,
                        title: r.get(2)?,
                        scene: r.get(3)?,
                        track: r.get(4)?,
                    },
                ))
            })?;
            for row in rows {
                let (src, ev) = row?;
                if let Some(&idx) = by_id.get(&src) {
                    docs[idx].events.push(ev);
                }
            }
        }

        {
            let mut stmt = self
                .conn
                .prepare("SELECT source_id, target_raw, heading, alias, line FROM links")?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    crate::model::WikiLink {
                        target: r.get(1)?,
                        heading: r.get(2)?,
                        alias: r.get(3)?,
                        line: r.get::<_, i64>(4)? as usize,
                    },
                ))
            })?;
            for row in rows {
                let (src, wl) = row?;
                if let Some(&idx) = by_id.get(&src) {
                    docs[idx].wikilinks.push(wl);
                }
            }
        }

        by_id.clear();
        Ok(docs)
    }

    /// Finds all linked backlinks pointing to an entity (by id, name, stem, or alias).
    pub fn backlinks_for(&self, entity_id: &str) -> Result<Vec<BacklinkHit>> {
        let docs = self.load_all_documents()?;
        let Some(target_doc) = docs.iter().find(|d| d.id == entity_id) else {
            return Ok(Vec::new());
        };
        let match_keys = entity_match_keys(target_doc);

        let mut hits = Vec::new();
        for doc in &docs {
            if doc.id == target_doc.id {
                continue;
            }
            let lines: Vec<&str> = doc.body.lines().collect();
            for link in &doc.wikilinks {
                if match_keys.contains(&link.target.to_ascii_lowercase()) {
                    let context = if link.line > 0 && link.line <= lines.len() {
                        lines[link.line - 1].trim().to_string()
                    } else {
                        format!("Frontmatter reference to [[{}]]", link.target)
                    };
                    hits.push(BacklinkHit {
                        source_id: doc.id.clone(),
                        source_name: doc.name.clone(),
                        source_path: doc.rel_path.clone(),
                        line: link.line,
                        context,
                    });
                }
            }
        }
        Ok(hits)
    }

    /// Scans other documents for plain-text mentions of an entity's name/aliases that aren't wrapped in `[[...]]`.
    pub fn unlinked_mentions_for(&self, entity_id: &str) -> Result<Vec<UnlinkedMention>> {
        let docs = self.load_all_documents()?;
        let Some(target_doc) = docs.iter().find(|d| d.id == entity_id) else {
            return Ok(Vec::new());
        };

        let mut terms = vec![target_doc.name.clone()];
        terms.extend(target_doc.aliases.iter().cloned());
        terms.retain(|t| t.len() >= 3);

        let mut mentions = Vec::new();
        for doc in &docs {
            if doc.id == target_doc.id {
                continue;
            }
            for (idx, line) in doc.body.lines().enumerate() {
                let lower = line.to_ascii_lowercase();
                for term in &terms {
                    let term_lower = term.to_ascii_lowercase();
                    if let Some(pos) = lower.find(&term_lower) {
                        let wrapped = pos >= 2
                            && &line.as_bytes()[pos - 2..pos] == b"[["
                            && line[pos + term.len()..].starts_with("]]");
                        if !wrapped {
                            mentions.push(UnlinkedMention {
                                source_id: doc.id.clone(),
                                source_name: doc.name.clone(),
                                source_path: doc.rel_path.clone(),
                                matched_term: term.clone(),
                                line: idx + 1,
                                context: line.trim().to_string(),
                            });
                            break;
                        }
                    }
                }
            }
        }
        Ok(mentions)
    }

    /// Vault-wide task aggregator (replaces Obsidian Tasks plugin natively).
    pub fn list_tasks(&self, include_done: bool) -> Result<Vec<VaultTask>> {
        let sql = if include_done {
            "SELECT t.entity_id, e.name, e.rel_path, t.line, t.text, t.done FROM tasks t JOIN entities e ON e.id = t.entity_id ORDER BY t.done ASC, e.name ASC, t.line ASC"
        } else {
            "SELECT t.entity_id, e.name, e.rel_path, t.line, t.text, t.done FROM tasks t JOIN entities e ON e.id = t.entity_id WHERE t.done = 0 ORDER BY e.name ASC, t.line ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], |r| {
            Ok(VaultTask {
                entity_id: r.get(0)?,
                entity_name: r.get(1)?,
                rel_path: r.get(2)?,
                line: r.get::<_, i64>(3)? as usize,
                text: r.get(4)?,
                done: r.get::<_, i64>(5)? != 0,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn stats(&self) -> Result<VaultStats> {
        let total_documents: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM entities", [], |r| r.get(0))?;
        let total_words: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(word_count), 0) FROM entities",
            [],
            |r| r.get(0),
        )?;
        let total_links: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM links", [], |r| r.get(0))?;
        let total_relations: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM relations", [], |r| r.get(0))?;
        let total_events: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))?;
        let total_tasks_open: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE done = 0",
            [],
            |r| r.get(0),
        )?;
        let total_tasks_done: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE done = 1",
            [],
            |r| r.get(0),
        )?;

        let mut by_type = BTreeMap::new();
        let mut stmt = self
            .conn
            .prepare("SELECT entity_type, COUNT(*) FROM entities GROUP BY entity_type")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        for row in rows {
            let (k, v) = row?;
            by_type.insert(k, v as usize);
        }

        Ok(VaultStats {
            total_documents: total_documents as usize,
            total_words: total_words as usize,
            total_links: total_links as usize,
            total_relations: total_relations as usize,
            total_events: total_events as usize,
            total_tasks_open: total_tasks_open as usize,
            total_tasks_done: total_tasks_done as usize,
            by_type,
        })
    }
}

pub fn entity_match_keys(doc: &ParsedDocument) -> Vec<String> {
    let mut keys = vec![
        doc.id.to_ascii_lowercase(),
        doc.name.to_ascii_lowercase(),
        Path::new(&doc.rel_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase(),
    ];
    for alias in &doc.aliases {
        keys.push(alias.to_ascii_lowercase());
    }
    keys
}

fn delete_doc_tx(tx: &rusqlite::Transaction<'_>, id: &str, rel_path: &str) -> Result<()> {
    tx.execute("DELETE FROM entities WHERE id = ?1 OR rel_path = ?2", params![id, rel_path])?;
    tx.execute("DELETE FROM links WHERE source_id = ?1", params![id])?;
    tx.execute("DELETE FROM relations WHERE source_id = ?1", params![id])?;
    tx.execute("DELETE FROM events WHERE entity_id = ?1", params![id])?;
    tx.execute("DELETE FROM tasks WHERE entity_id = ?1", params![id])?;
    tx.execute("DELETE FROM entities_fts WHERE id = ?1", params![id])?;
    Ok(())
}

fn insert_doc_tx(tx: &rusqlite::Transaction<'_>, doc: &ParsedDocument) -> Result<()> {
    let aliases_json = serde_json::to_string(&doc.aliases)?;
    let tags_json = serde_json::to_string(&doc.tags)?;
    let props_json = serde_json::to_string(&doc.properties)?;

    tx.execute(
        r#"
        INSERT OR REPLACE INTO entities (
            id, rel_path, entity_type, schema_name, name, aliases_json, avatar,
            status, tags_json, birth_date, death_date, scene_date, pov, word_count,
            properties_json, body
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
        "#,
        params![
            doc.id,
            doc.rel_path,
            doc.entity_type,
            doc.schema,
            doc.name,
            aliases_json,
            doc.avatar,
            doc.status,
            tags_json,
            doc.birth_date,
            doc.death_date,
            doc.scene_date,
            doc.pov,
            doc.word_count as i64,
            props_json,
            doc.body,
        ],
    )?;

    tx.execute(
        "INSERT INTO entities_fts (id, name, aliases, tags, body) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            doc.id,
            doc.name,
            doc.aliases.join(" "),
            doc.tags.join(" "),
            doc.body,
        ],
    )?;

    for wl in &doc.wikilinks {
        tx.execute(
            "INSERT INTO links (source_id, target_raw, heading, alias, line) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![doc.id, wl.target, wl.heading, wl.alias, wl.line as i64],
        )?;
    }
    for rel in &doc.relations {
        tx.execute(
            "INSERT INTO relations (source_id, target_raw, kind, span, note) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![doc.id, rel.target, rel.kind, rel.span, rel.note],
        )?;
    }
    for ev in &doc.events {
        tx.execute(
            "INSERT INTO events (entity_id, event_date, title, scene, track) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![doc.id, ev.date, ev.title, ev.scene, ev.track],
        )?;
    }
    for task in &doc.tasks {
        tx.execute(
            "INSERT INTO tasks (entity_id, line, text, done) VALUES (?1, ?2, ?3, ?4)",
            params![doc.id, task.line as i64, task.text, if task.done { 1 } else { 0 }],
        )?;
    }
    Ok(())
}

fn row_to_summary(r: &rusqlite::Row<'_>) -> rusqlite::Result<EntitySummary> {
    let tags_json: String = r.get(7)?;
    Ok(EntitySummary {
        id: r.get(0)?,
        rel_path: r.get(1)?,
        entity_type: r.get(2)?,
        name: r.get(3)?,
        avatar: r.get(4)?,
        status: r.get(5)?,
        word_count: r.get::<_, i64>(6)? as usize,
        tags: serde_json::from_str(&tags_json).unwrap_or_default(),
        snippet: None,
    })
}

fn build_fts_query(raw: &str) -> String {
    raw.split_whitespace()
        .filter_map(|tok| {
            let clean: String = tok
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if clean.is_empty() {
                None
            } else {
                Some(format!("\"{clean}\"*"))
            }
        })
        .collect::<Vec<_>>()
        .join(" AND ")
}
