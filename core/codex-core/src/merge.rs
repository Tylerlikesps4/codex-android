use crate::error::Result;
use crate::parser::split_frontmatter;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeConflict {
    pub scope: String,
    pub key_or_paragraph: String,
    pub ours: String,
    pub theirs: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeResult {
    pub merged_content: String,
    pub clean: bool,
    pub conflicts: Vec<MergeConflict>,
}

/// 3-Way Semantic Markdown + YAML Merger.
///
/// Solves Obsidian mobile's notorious `MyNote (1).md` sync duplication problem by merging
/// YAML frontmatter keys at the field level and Markdown body paragraphs independently.
/// Conflicts are only emitted when both sides modify the *exact same* YAML key or paragraph
/// to two different values.
pub fn semantic_merge_markdown(base: &str, ours: &str, theirs: &str) -> Result<MergeResult> {
    if ours == theirs {
        return Ok(MergeResult {
            merged_content: ours.to_string(),
            clean: true,
            conflicts: Vec::new(),
        });
    }
    if ours == base {
        return Ok(MergeResult {
            merged_content: theirs.to_string(),
            clean: true,
            conflicts: Vec::new(),
        });
    }
    if theirs == base {
        return Ok(MergeResult {
            merged_content: ours.to_string(),
            clean: true,
            conflicts: Vec::new(),
        });
    }

    let (base_yaml, base_body) = split_frontmatter(base);
    let (ours_yaml, ours_body) = split_frontmatter(ours);
    let (theirs_yaml, theirs_body) = split_frontmatter(theirs);

    let mut conflicts = Vec::new();

    // 1. Field-level 3-way YAML merge
    let merged_yaml = merge_yaml_maps(base_yaml, ours_yaml, theirs_yaml, &mut conflicts)?;

    // 2. Paragraph-level 3-way Markdown body merge
    let merged_body = merge_paragraphs(base_body, ours_body, theirs_body, &mut conflicts);

    let mut out = String::new();
    if let Some(yaml_block) = merged_yaml {
        out.push_str("---\n");
        out.push_str(yaml_block.trim_end_matches('\n'));
        out.push_str("\n---\n");
    }
    out.push_str(&merged_body);

    Ok(MergeResult {
        merged_content: out,
        clean: conflicts.is_empty(),
        conflicts,
    })
}

fn parse_yaml_map(raw: Option<&str>) -> Result<serde_yaml::Mapping> {
    match raw {
        Some(s) if !s.trim().is_empty() => {
            let val: serde_yaml::Value = serde_yaml::from_str(s)?;
            Ok(match val {
                serde_yaml::Value::Mapping(m) => m,
                _ => serde_yaml::Mapping::new(),
            })
        }
        _ => Ok(serde_yaml::Mapping::new()),
    }
}

fn merge_yaml_maps(
    base_raw: Option<&str>,
    ours_raw: Option<&str>,
    theirs_raw: Option<&str>,
    conflicts: &mut Vec<MergeConflict>,
) -> Result<Option<String>> {
    if base_raw.is_none() && ours_raw.is_none() && theirs_raw.is_none() {
        return Ok(None);
    }

    let base_map = parse_yaml_map(base_raw)?;
    let ours_map = parse_yaml_map(ours_raw)?;
    let theirs_map = parse_yaml_map(theirs_raw)?;

    let mut keys: BTreeSet<String> = BTreeSet::new();
    for m in [&base_map, &ours_map, &theirs_map] {
        for (k, _) in m {
            if let Some(ks) = k.as_str() {
                keys.insert(ks.to_string());
            }
        }
    }

    let mut merged = serde_yaml::Mapping::new();
    for key in keys {
        let yk = serde_yaml::Value::String(key.clone());
        let bv = base_map.get(&yk);
        let ov = ours_map.get(&yk);
        let tv = theirs_map.get(&yk);

        let chosen = if ov == tv {
            ov.cloned()
        } else if ov == bv {
            tv.cloned()
        } else if tv == bv {
            ov.cloned()
        } else {
            conflicts.push(MergeConflict {
                scope: "frontmatter".into(),
                key_or_paragraph: key.clone(),
                ours: format_yaml_opt(ov),
                theirs: format_yaml_opt(tv),
            });
            // Keep ours by default while surfacing structured conflict for UI resolver.
            ov.cloned()
        };

        if let Some(v) = chosen {
            merged.insert(yk, v);
        }
    }

    if merged.is_empty() {
        return Ok(None);
    }

    let serialized = serde_yaml::to_string(&serde_yaml::Value::Mapping(merged))?;
    let clean = serialized.strip_prefix("---\n").unwrap_or(&serialized).to_string();
    Ok(Some(clean))
}

fn format_yaml_opt(v: Option<&serde_yaml::Value>) -> String {
    match v {
        Some(val) => serde_yaml::to_string(val).unwrap_or_default().trim().to_string(),
        None => "<deleted>".into(),
    }
}

fn merge_paragraphs(
    base: &str,
    ours: &str,
    theirs: &str,
    conflicts: &mut Vec<MergeConflict>,
) -> String {
    if ours == theirs {
        return ours.to_string();
    }
    if ours == base {
        return theirs.to_string();
    }
    if theirs == base {
        return ours.to_string();
    }

    let bp: Vec<&str> = base.split("\n\n").collect();
    let op: Vec<&str> = ours.split("\n\n").collect();
    let tp: Vec<&str> = theirs.split("\n\n").collect();
    let max_len = bp.len().max(op.len()).max(tp.len());

    let mut result = Vec::with_capacity(max_len);
    for i in 0..max_len {
        let b = bp.get(i).copied().unwrap_or("");
        let o = op.get(i).copied().unwrap_or("");
        let t = tp.get(i).copied().unwrap_or("");

        if o == t {
            if !o.is_empty() || i < op.len() {
                result.push(o.to_string());
            }
        } else if o == b {
            if !t.is_empty() || i < tp.len() {
                result.push(t.to_string());
            }
        } else if t == b {
            if !o.is_empty() || i < op.len() {
                result.push(o.to_string());
            }
        } else {
            conflicts.push(MergeConflict {
                scope: "body".into(),
                key_or_paragraph: format!("paragraph_{}", i + 1),
                ours: o.to_string(),
                theirs: t.to_string(),
            });
            result.push(format!(
                "<<<<<<< LOCAL\n{o}\n=======\n{t}\n>>>>>>> REMOTE"
            ));
        }
    }

    result.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanly_merges_yaml_field_and_body_edits_without_conflict() {
        let base = "---\nname: Aria Vance\nstatus: alive\n---\n\nParagraph one.\n\nParagraph two.\n";
        // Phone updated status in Sheet Mode
        let ours = "---\nname: Aria Vance\nstatus: missing\n---\n\nParagraph one.\n\nParagraph two.\n";
        // Desktop edited Paragraph two in Obsidian
        let theirs = "---\nname: Aria Vance\nstatus: alive\n---\n\nParagraph one.\n\nParagraph two expanded with lore.\n";

        let res = semantic_merge_markdown(base, ours, theirs).unwrap();
        assert!(res.clean, "expected zero conflicts, got {:?}", res.conflicts);
        assert!(res.merged_content.contains("status: missing"));
        assert!(res
            .merged_content
            .contains("Paragraph two expanded with lore."));
    }
}
