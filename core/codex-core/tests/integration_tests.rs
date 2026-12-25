use codex_core::chronology::{build_lore_timeline, load_outline, run_continuity_linter};
use codex_core::compiler::{compile_to_epub, compile_to_markdown, CompileOptions};
use codex_core::graph::build_graph;
use codex_core::importers::import_csp2_json;
use codex_core::index::VaultIndex;
use codex_core::merge::semantic_merge_markdown;
use codex_core::parser::{parse_document, patch_frontmatter_key};
use codex_core::schema::{load_vault_schemas, overlay_schema};
use codex_core::vault::{load_vault_config, read_snapshot, save_document_with_snapshot};
use std::fs;
use std::path::PathBuf;

fn sample_vault_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../sample-vault")
}

#[test]
fn sample_vault_index_search_backlinks_and_tasks() {
    let root = sample_vault_path();
    let mut idx = VaultIndex::open_in_memory(&root).unwrap();
    let count = idx.rebuild_all().unwrap();
    assert_eq!(count, 8); // 7 story/world entities + sample-vault/README.md

    let hits = idx.search("Glasswright", 10).unwrap();
    assert!(hits.iter().any(|h| h.id == "char_aria_vance"));

    let backlinks = idx.backlinks_for("item_sunshard_blade").unwrap();
    assert!(backlinks.len() >= 3);

    let open_tasks = idx.list_tasks(false).unwrap();
    assert!(open_tasks.len() >= 2);
}

#[test]
fn era_scrubber_switches_mentor_to_rival_across_years() {
    let root = sample_vault_path();
    let cfg = load_vault_config(&root).unwrap();
    let mut idx = VaultIndex::open_in_memory(&root).unwrap();
    idx.rebuild_all().unwrap();
    let docs = idx.load_all_documents().unwrap();

    let graph_405 = build_graph(&docs, &cfg.calendar, Some("3A-405-06-01"), true, 20);
    assert!(graph_405
        .edges
        .iter()
        .any(|e| e.source == "char_aria_vance" && e.kind == "mentor"));
    assert!(!graph_405
        .edges
        .iter()
        .any(|e| e.source == "char_aria_vance" && e.kind == "rival"));

    let graph_411 = build_graph(&docs, &cfg.calendar, Some("3A-411-01-14"), true, 20);
    assert!(graph_411
        .edges
        .iter()
        .any(|e| e.source == "char_aria_vance" && e.kind == "rival"));
    assert!(!graph_411
        .edges
        .iter()
        .any(|e| e.source == "char_aria_vance" && e.kind == "mentor"));
}

#[test]
fn dual_chronology_and_continuity_linter_clean_on_sample_vault() {
    let root = sample_vault_path();
    let cfg = load_vault_config(&root).unwrap();
    let mut idx = VaultIndex::open_in_memory(&root).unwrap();
    idx.rebuild_all().unwrap();
    let docs = idx.load_all_documents().unwrap();

    let issues = run_continuity_linter(&docs, &cfg.calendar);
    assert!(issues.is_empty(), "Expected clean sample vault, got: {issues:?}");

    let timeline = build_lore_timeline(&docs, &cfg.calendar);
    assert!(timeline.len() >= 6);
    // Flashback scene (3A-409-11-02) appears chronologically BEFORE opening scene (3A-411-01-14)
    let pos_flashback = timeline
        .iter()
        .position(|e| e.entity_id == "ch01-s02-flashback")
        .unwrap();
    let pos_arrival = timeline
        .iter()
        .position(|e| e.entity_id == "ch01-s01-arrival")
        .unwrap();
    assert!(pos_flashback < pos_arrival);
}

#[test]
fn schema_overlay_preserves_unknown_properties() {
    let root = sample_vault_path();
    let schemas = load_vault_schemas(&root).unwrap();
    let char_schema = schemas.get("character").unwrap();

    let raw = "---\nid: c1\ntype: character\nname: Test\nstatus: alive\ncustom_unknown_key: keep_me\n---\nBody.\n";
    let doc = parse_document("Entities/Characters/test.md", raw).unwrap();
    let resolved = overlay_schema(&doc, char_schema);
    assert_eq!(
        resolved.extra_properties.get("custom_unknown_key"),
        Some(&serde_json::json!("keep_me"))
    );
}

#[test]
fn atomic_snapshot_and_epub_compiler_and_csp2_importer() {
    let tmp = std::env::temp_dir().join(format!("codex_int_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    // 1. Atomic write + rolling gzip snapshot + restore
    let rel = "Notes/snap.md";
    save_document_with_snapshot(&tmp, rel, "---\nname: V1\n---\nFirst version\n", 5).unwrap();
    let snap = save_document_with_snapshot(&tmp, rel, "---\nname: V2\n---\nSecond version\n", 5)
        .unwrap()
        .expect("snapshot should be created on overwrite");
    let restored = read_snapshot(&snap).unwrap();
    assert!(restored.contains("First version"));

    // 2. Patch frontmatter losslessly
    let patched = patch_frontmatter_key(
        &restored,
        "status",
        serde_yaml::Value::String("archived".into()),
    )
    .unwrap();
    assert!(patched.ends_with("First version\n"));

    // 3. Semantic 3-way merge conflict detection
    let merge = semantic_merge_markdown(
        "---\nstatus: draft\n---\n\nLine A",
        "---\nstatus: revised\n---\n\nLine A",
        "---\nstatus: final\n---\n\nLine A",
    )
    .unwrap();
    assert!(!merge.clean);
    assert_eq!(merge.conflicts.len(), 1);

    // 4. Offline EPUB 3 compilation
    let sample = sample_vault_path();
    let mut idx = VaultIndex::open_in_memory(&sample).unwrap();
    idx.rebuild_all().unwrap();
    let docs = idx.load_all_documents().unwrap();
    let outline = load_outline(&sample.join("Manuscript/book-1.outline.yaml")).unwrap();

    let md = compile_to_markdown(&outline, &docs, &CompileOptions::default());
    assert!(!md.contains("Internal writer note"));
    assert!(md.contains("Master Thorne"));

    let epub_path = tmp.join("book.epub");
    let chapters = compile_to_epub(&outline, &docs, &CompileOptions::default(), &epub_path).unwrap();
    assert_eq!(chapters, 1);
    assert!(fs::metadata(&epub_path).unwrap().len() > 500);

    // 5. Tolerant CSP2 backup importer (including 1 corrupted entry)
    let csp2 = r#"{
      "characters": [
        {"name": "Lyra", "birthday": "3A-395-02-01", "fields": [{"question": "Fear", "answer": "Deep water"}]},
        "corrupted_entry_not_an_object"
      ],
      "items": [{"name": "Glass Compass", "description": "Points toward active rifts."}]
    }"#;
    let report = import_csp2_json(csp2, &tmp).unwrap();
    assert_eq!(report.imported_entities, 2);
    assert_eq!(report.skipped_corrupted, 1);
    assert!(tmp.join("Entities/Characters/lyra.md").is_file());

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn json_jni_api_round_trip_end_to_end() {
    use codex_core::api;

    let tmp = std::env::temp_dir().join(format!("codex_api_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let vp = tmp.to_str().unwrap();

    // Save two entities via JSON API
    let save1 = api::save_document_json(
        vp,
        "Entities/Characters/aria.md",
        "---\nid: aria\ntype: character\nname: Aria Vance\naliases: [Glasswright]\nstatus: alive\nbirth_date: \"3A-389-04-12\"\nrelations:\n  - target: \"[[Kael]]\"\n    kind: mentor\n    span: \"3A-402..3A-409\"\n---\n# Aria Vance\n\n- [ ] Test task\n",
    );
    assert!(!save1.contains("\"error\""), "save1 failed: {save1}");

    let save2 = api::save_document_json(
        vp,
        "Entities/Characters/kael.md",
        "---\nid: kael\ntype: character\nname: Kael\nstatus: alive\n---\n# Kael\n\nMentions Aria Vance unlinked and [[Aria Vance]] linked.\n",
    );
    assert!(!save2.contains("\"error\""), "save2 failed: {save2}");

    // Patch property losslessly
    let patched = api::patch_property_json(vp, "Entities/Characters/aria.md", "status", "\"missing\"");
    assert!(patched.contains("\"status\":\"missing\""), "patch failed: {patched}");

    // Search, backlinks+unlinked, tasks, schemas, graph, lint+timeline
    let search = api::search_json(vp, "Glasswright", 10);
    assert!(search.contains("\"id\":\"aria\""), "search failed: {search}");

    let links = api::backlinks_and_unlinked_json(vp, "aria");
    assert!(links.contains("\"backlinks\""), "links failed: {links}");
    assert!(links.contains("\"unlinked\""), "unlinked failed: {links}");

    let tasks = api::list_tasks_json(vp, false);
    assert!(tasks.contains("Test task"), "tasks failed: {tasks}");

    let schemas = api::load_schemas_json(vp);
    assert!(schemas.contains("\"character\""), "schemas failed: {schemas}");

    let graph = api::build_graph_json(vp, Some("3A-405-01-01"), true);
    assert!(graph.contains("\"kind\":\"mentor\""), "graph failed: {graph}");

    let lint = api::lint_and_timeline_json(vp);
    assert!(lint.contains("\"timeline\""), "lint failed: {lint}");

    let _ = fs::remove_dir_all(&tmp);
}
