use crate::error::Result;
use crate::vault::atomic_write;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportReport {
    pub imported_entities: usize,
    pub skipped_corrupted: usize,
    pub warnings: Vec<String>,
}

/// Tolerant, crash-safe importer for Character Story Planner 2 (CSP2) JSON backups.
/// Converts opaque CSP2 database exports into open Codex `.md` files with YAML frontmatter.
pub fn import_csp2_json(raw_json: &str, target_vault_root: &Path) -> Result<ImportReport> {
    let parsed: serde_json::Value = serde_json::from_str(raw_json)?;
    let mut imported = 0usize;
    let mut skipped = 0usize;
    let mut warnings = Vec::new();

    let buckets = [
        ("characters", "character", "Entities/Characters"),
        ("locations", "location", "Entities/Locations"),
        ("places", "location", "Entities/Locations"),
        ("groups", "faction", "Entities/Factions"),
        ("factions", "faction", "Entities/Factions"),
        ("races", "species", "Entities/Species"),
        ("items", "item", "Entities/Items"),
        ("creatures", "creature", "Entities/Creatures"),
        ("deities", "deity", "Entities/Deities"),
        ("scenes", "scene", "Manuscript/Scenes"),
    ];

    for (json_key, entity_type, folder) in buckets {
        let Some(arr) = parsed.get(json_key).and_then(|v| v.as_array()) else {
            continue;
        };
        for (idx, item) in arr.iter().enumerate() {
            let Some(obj) = item.as_object() else {
                skipped += 1;
                warnings.push(format!("Skipped malformed object at {json_key}[{idx}]"));
                continue;
            };
            let name = obj
                .get("name")
                .or_else(|| obj.get("title"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Untitled")
                .to_string();

            let slug = slugify(&name, idx);
            let mut fm: BTreeMap<String, serde_json::Value> = BTreeMap::new();
            fm.insert("id".into(), serde_json::json!(format!("{entity_type}_{slug}")));
            fm.insert("type".into(), serde_json::json!(entity_type));
            fm.insert("name".into(), serde_json::json!(name));

            if let Some(bd) = obj.get("birthday").or_else(|| obj.get("birth_date")) {
                if let Some(s) = bd.as_str() {
                    if !s.trim().is_empty() {
                        fm.insert("birth_date".into(), serde_json::json!(s.trim()));
                    }
                }
            }

            let mut body = format!("# {name}\n\n");
            if let Some(desc) = obj
                .get("description")
                .or_else(|| obj.get("notes"))
                .and_then(|v| v.as_str())
            {
                body.push_str(desc.trim());
                body.push_str("\n\n");
            }

            // Convert CSP2 questionnaire answers into readable Markdown sections.
            if let Some(fields) = obj.get("fields").and_then(|v| v.as_array()) {
                for f in fields {
                    let q = f
                        .get("question")
                        .or_else(|| f.get("label"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("Detail");
                    let a = f
                        .get("answer")
                        .or_else(|| f.get("value"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if !a.trim().is_empty() {
                        body.push_str(&format!("## {}\n{}\n\n", q.trim(), a.trim()));
                    }
                }
            }

            let yaml = serde_yaml::to_string(&fm)?;
            let yaml_clean = yaml.strip_prefix("---\n").unwrap_or(&yaml);
            let md = format!("---\n{}---\n\n{}", yaml_clean, body);
            let out_path = target_vault_root.join(folder).join(format!("{slug}.md"));
            atomic_write(&out_path, md.as_bytes())?;
            imported += 1;
        }
    }

    Ok(ImportReport {
        imported_entities: imported,
        skipped_corrupted: skipped,
        warnings,
    })
}

fn slugify(name: &str, fallback_idx: usize) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = s.trim_matches('-').to_string();
    if trimmed.is_empty() {
        format!("entry-{fallback_idx}")
    } else {
        trimmed
    }
}
