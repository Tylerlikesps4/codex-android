//! High-level JSON API consumed by Android JNI (`jni_bridge.rs`) and integration tests.
//! Every function returns a valid JSON string (either payload or `{"error":"..."}`).

use crate::chronology::{build_lore_timeline, load_outline, run_continuity_linter};
use crate::compiler::{
    compile_to_epub, compile_to_fountain, compile_to_html, compile_to_markdown, CompileOptions,
};
use crate::error::Result;
use crate::graph::build_graph;
use crate::importers::import_csp2_json;
use crate::index::VaultIndex;
use crate::merge::semantic_merge_markdown;
use crate::parser::{parse_document, patch_frontmatter_key};
use crate::schema::{load_vault_schemas, save_schema, EntitySchema};
use crate::vault::{atomic_write, load_vault_config, save_document_with_snapshot};
use std::fs;
use std::path::Path;

fn wrap_json(res: Result<String>) -> String {
    match res {
        Ok(s) => s,
        Err(e) => serde_json::json!({ "error": e.to_string() }).to_string(),
    }
}

pub fn rebuild_and_stats_json(vault_path: &str) -> String {
    wrap_json((|| {
        let mut idx = VaultIndex::open(Path::new(vault_path))?;
        idx.rebuild_all()?;
        let stats = idx.stats()?;
        Ok(serde_json::to_string(&stats)?)
    })())
}

pub fn load_all_documents_json(vault_path: &str) -> String {
    wrap_json((|| {
        let idx = VaultIndex::open(Path::new(vault_path))?;
        let docs = idx.load_all_documents()?;
        Ok(serde_json::to_string(&docs)?)
    })())
}

pub fn save_document_json(vault_path: &str, rel_path: &str, content: &str) -> String {
    wrap_json((|| {
        let root = Path::new(vault_path);
        let cfg = load_vault_config(root)?;
        let snapshot = save_document_with_snapshot(root, rel_path, content, cfg.max_snapshots_per_file)?;
        let doc = parse_document(rel_path, content)?;
        let mut idx = VaultIndex::open(root)?;
        idx.index_document(&doc)?;
        Ok(serde_json::to_string(&serde_json::json!({
            "document": doc,
            "snapshot": snapshot.map(|p| p.to_string_lossy().to_string()),
        }))?)
    })())
}

pub fn patch_property_json(
    vault_path: &str,
    rel_path: &str,
    key: &str,
    value_json: &str,
) -> String {
    wrap_json((|| {
        let root = Path::new(vault_path);
        let abs = root.join(rel_path);
        let orig = fs::read_to_string(&abs)?;
        let json_val: serde_json::Value = serde_json::from_str(value_json)?;
        let yaml_val: serde_yaml::Value = serde_yaml::to_value(json_val)?;
        let patched = patch_frontmatter_key(&orig, key, yaml_val)?;
        let cfg = load_vault_config(root)?;
        save_document_with_snapshot(root, rel_path, &patched, cfg.max_snapshots_per_file)?;
        let doc = parse_document(rel_path, &patched)?;
        let mut idx = VaultIndex::open(root)?;
        idx.index_document(&doc)?;
        Ok(serde_json::to_string(&doc)?)
    })())
}

pub fn search_json(vault_path: &str, query: &str, limit: usize) -> String {
    wrap_json((|| {
        let idx = VaultIndex::open(Path::new(vault_path))?;
        let hits = idx.search(query, limit.max(1))?;
        Ok(serde_json::to_string(&hits)?)
    })())
}

pub fn backlinks_and_unlinked_json(vault_path: &str, entity_id: &str) -> String {
    wrap_json((|| {
        let idx = VaultIndex::open(Path::new(vault_path))?;
        let backlinks = idx.backlinks_for(entity_id)?;
        let unlinked = idx.unlinked_mentions_for(entity_id)?;
        Ok(serde_json::to_string(&serde_json::json!({
            "backlinks": backlinks,
            "unlinked": unlinked,
        }))?)
    })())
}

pub fn list_tasks_json(vault_path: &str, include_done: bool) -> String {
    wrap_json((|| {
        let idx = VaultIndex::open(Path::new(vault_path))?;
        let tasks = idx.list_tasks(include_done)?;
        Ok(serde_json::to_string(&tasks)?)
    })())
}

pub fn load_schemas_json(vault_path: &str) -> String {
    wrap_json((|| {
        let schemas = load_vault_schemas(Path::new(vault_path))?;
        let list: Vec<EntitySchema> = schemas.into_values().collect();
        Ok(serde_json::to_string(&list)?)
    })())
}

pub fn save_schema_json(vault_path: &str, schema_json: &str) -> String {
    wrap_json((|| {
        let schema: EntitySchema = serde_json::from_str(schema_json)?;
        let path = save_schema(Path::new(vault_path), &schema)?;
        Ok(serde_json::to_string(&serde_json::json!({
            "saved": path.to_string_lossy(),
            "schema": schema,
        }))?)
    })())
}

pub fn lint_and_timeline_json(vault_path: &str) -> String {
    wrap_json((|| {
        let root = Path::new(vault_path);
        let cfg = load_vault_config(root)?;
        let idx = VaultIndex::open(root)?;
        let docs = idx.load_all_documents()?;
        let issues = run_continuity_linter(&docs, &cfg.calendar);
        let timeline = build_lore_timeline(&docs, &cfg.calendar);
        Ok(serde_json::to_string(&serde_json::json!({
            "issues": issues,
            "timeline": timeline,
        }))?)
    })())
}

pub fn build_graph_json(vault_path: &str, at_date: Option<&str>, typed_only: bool) -> String {
    wrap_json((|| {
        let root = Path::new(vault_path);
        let cfg = load_vault_config(root)?;
        let idx = VaultIndex::open(root)?;
        let docs = idx.load_all_documents()?;
        let snapshot = build_graph(&docs, &cfg.calendar, at_date, typed_only, 80);
        Ok(serde_json::to_string(&snapshot)?)
    })())
}

pub fn compile_manuscript_json(
    vault_path: &str,
    outline_rel_path: &str,
    format: &str,
    output_path: &str,
) -> String {
    wrap_json((|| {
        let root = Path::new(vault_path);
        let idx = VaultIndex::open(root)?;
        let docs = idx.load_all_documents()?;
        let outline = load_outline(&root.join(outline_rel_path))?;
        let opts = CompileOptions::default();
        let out = Path::new(output_path);

        let (bytes, preview, chapters) = match format.to_ascii_lowercase().as_str() {
            "epub" => {
                let ch = compile_to_epub(&outline, &docs, &opts, out)?;
                let sz = fs::metadata(out)?.len() as usize;
                let md_preview = compile_to_markdown(&outline, &docs, &opts);
                (sz, md_preview, ch)
            }
            "html" => {
                let html = compile_to_html(&outline, &docs, &opts);
                atomic_write(out, html.as_bytes())?;
                (html.len(), html, outline.acts.iter().map(|a| a.chapters.len()).sum())
            }
            "fountain" => {
                let ftn = compile_to_fountain(&outline, &docs, &opts);
                atomic_write(out, ftn.as_bytes())?;
                (ftn.len(), ftn, outline.acts.iter().map(|a| a.chapters.len()).sum())
            }
            _ => {
                let md = compile_to_markdown(&outline, &docs, &opts);
                atomic_write(out, md.as_bytes())?;
                (md.len(), md, outline.acts.iter().map(|a| a.chapters.len()).sum())
            }
        };

        Ok(serde_json::to_string(&serde_json::json!({
            "format": format,
            "output_path": output_path,
            "bytes": bytes,
            "chapters": chapters,
            "preview": preview.chars().take(1800).collect::<String>(),
        }))?)
    })())
}

pub fn semantic_merge_json(base: &str, ours: &str, theirs: &str) -> String {
    wrap_json((|| {
        let res = semantic_merge_markdown(base, ours, theirs)?;
        Ok(serde_json::to_string(&res)?)
    })())
}

pub fn import_csp2_json_str(raw_json: &str, vault_path: &str) -> String {
    wrap_json((|| {
        let root = Path::new(vault_path);
        let report = import_csp2_json(raw_json, root)?;
        let mut idx = VaultIndex::open(root)?;
        idx.rebuild_all()?;
        Ok(serde_json::to_string(&report)?)
    })())
}
