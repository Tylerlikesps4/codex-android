use crate::error::{CodexError, Result};
use crate::model::{EntityEvent, ParsedDocument, TaskItem, TypedRelation, WikiLink};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Splits a Markdown file into `(Option<raw_yaml>, body)` without modifying line endings or body bytes.
pub fn split_frontmatter(input: &str) -> (Option<&str>, &str) {
    let trimmed_bom = input.strip_prefix('\u{feff}').unwrap_or(input);
    let rest = if let Some(r) = trimmed_bom.strip_prefix("---\r\n") {
        r
    } else if let Some(r) = trimmed_bom.strip_prefix("---\n") {
        r
    } else {
        return (None, input);
    };

    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        let stripped = line.trim_end_matches(&['\r', '\n'][..]);
        if stripped == "---" || stripped == "..." {
            let yaml = &rest[..offset];
            let body = &rest[offset + line.len()..];
            return (Some(yaml), body);
        }
        offset += line.len();
    }

    // Handle closing delimiter at EOF with no trailing newline.
    if rest[offset..].trim() == "---" || rest[offset..].trim() == "..." {
        return (Some(&rest[..offset]), "");
    }

    (None, input)
}

/// Losslessly patches or inserts a single top-level YAML frontmatter key while leaving the
/// Markdown body byte-for-byte identical and preserving all other YAML keys.
pub fn patch_frontmatter_key(
    original_content: &str,
    key: &str,
    value: serde_yaml::Value,
) -> Result<String> {
    let (raw_yaml, body) = split_frontmatter(original_content);
    let mut mapping = match raw_yaml {
        Some(yaml_str) if !yaml_str.trim().is_empty() => {
            let parsed: serde_yaml::Value = serde_yaml::from_str(yaml_str)?;
            match parsed {
                serde_yaml::Value::Mapping(m) => m,
                _ => serde_yaml::Mapping::new(),
            }
        }
        _ => serde_yaml::Mapping::new(),
    };

    mapping.insert(serde_yaml::Value::String(key.to_string()), value);
    let serialized = serde_yaml::to_string(&serde_yaml::Value::Mapping(mapping))?;
    let serialized_clean = serialized
        .strip_prefix("---\n")
        .unwrap_or(&serialized)
        .trim_end_matches('\n');

    let mut out = String::with_capacity(serialized_clean.len() + body.len() + 16);
    out.push_str("---\n");
    out.push_str(serialized_clean);
    out.push_str("\n---\n");
    out.push_str(body);
    Ok(out)
}

/// Parses a vault Markdown document into a structured `ParsedDocument`.
pub fn parse_document(rel_path: &str, content: &str) -> Result<ParsedDocument> {
    let (raw_yaml, body) = split_frontmatter(content);

    let mut properties: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    let mut id: Option<String> = None;
    let mut entity_type = infer_type_from_path(rel_path);
    let mut schema: Option<String> = None;
    let mut name: Option<String> = None;
    let mut aliases: Vec<String> = Vec::new();
    let mut avatar: Option<String> = None;
    let mut status: Option<String> = None;
    let mut tags_set: BTreeSet<String> = BTreeSet::new();
    let mut birth_date: Option<String> = None;
    let mut death_date: Option<String> = None;
    let mut scene_date: Option<String> = None;
    let mut pov: Option<String> = None;
    let mut relations: Vec<TypedRelation> = Vec::new();
    let mut events: Vec<EntityEvent> = Vec::new();

    if let Some(yaml_str) = raw_yaml {
        if !yaml_str.trim().is_empty() {
            let yaml_val: serde_yaml::Value = serde_yaml::from_str(yaml_str)
                .map_err(|e| CodexError::Parse(format!("{rel_path}: {e}")))?;
            if let Ok(json_val) = serde_json::to_value(&yaml_val) {
                if let Some(obj) = json_val.as_object() {
                    for (k, v) in obj {
                        properties.insert(k.clone(), v.clone());
                    }
                    id = obj.get("id").and_then(|v| v.as_str()).map(ToString::to_string);
                    if let Some(t) = obj.get("type").and_then(|v| v.as_str()) {
                        entity_type = t.to_ascii_lowercase();
                    }
                    schema = obj
                        .get("schema")
                        .and_then(|v| v.as_str())
                        .map(ToString::to_string);
                    name = obj
                        .get("name")
                        .or_else(|| obj.get("title"))
                        .and_then(|v| v.as_str())
                        .map(ToString::to_string);
                    if let Some(arr) = obj.get("aliases").and_then(|v| v.as_array()) {
                        for a in arr {
                            if let Some(s) = a.as_str() {
                                if !s.trim().is_empty() {
                                    aliases.push(s.trim().to_string());
                                }
                            }
                        }
                    }
                    avatar = obj
                        .get("avatar")
                        .and_then(|v| v.as_str())
                        .map(ToString::to_string);
                    status = obj
                        .get("status")
                        .and_then(|v| v.as_str())
                        .map(ToString::to_string);
                    if let Some(tag_val) = obj.get("tags") {
                        extract_yaml_tags(tag_val, &mut tags_set);
                    }
                    birth_date = value_as_string(obj.get("birth_date"));
                    death_date = value_as_string(obj.get("death_date"));
                    scene_date = value_as_string(obj.get("scene_date").or_else(|| obj.get("date")));
                    pov = obj
                        .get("pov")
                        .and_then(|v| v.as_str())
                        .map(strip_wikilink_brackets);

                    if let Some(rel_val) = obj.get("relations") {
                        if let Ok(mut parsed_rels) =
                            serde_json::from_value::<Vec<TypedRelation>>(rel_val.clone())
                        {
                            for r in &mut parsed_rels {
                                r.target = strip_wikilink_brackets(&r.target);
                            }
                            relations = parsed_rels;
                        }
                    }
                    if let Some(ev_val) = obj.get("events") {
                        if let Ok(mut parsed_events) =
                            serde_json::from_value::<Vec<EntityEvent>>(ev_val.clone())
                        {
                            for ev in &mut parsed_events {
                                if let Some(s) = &ev.scene {
                                    ev.scene = Some(strip_wikilink_brackets(s));
                                }
                            }
                            events = parsed_events;
                        }
                    }
                }
            }
        }
    }

    // Fallback title: first H1 heading or filename stem.
    let resolved_name = name
        .or_else(|| extract_first_h1(body))
        .unwrap_or_else(|| filename_stem(rel_path));

    let resolved_id = id.unwrap_or_else(|| slugify_path(rel_path));

    // Extract wikilinks, inline #tags, and - [ ] tasks from body (and wikilinks inside frontmatter).
    let mut wikilinks = extract_wikilinks(body);
    if let Some(yaml_str) = raw_yaml {
        for mut wl in extract_wikilinks(yaml_str) {
            wl.line = 0;
            wikilinks.push(wl);
        }
    }
    extract_inline_tags(body, &mut tags_set);
    let tasks = extract_tasks(body);
    let word_count = count_prose_words(body);

    Ok(ParsedDocument {
        id: resolved_id,
        rel_path: rel_path.to_string(),
        entity_type,
        schema,
        name: resolved_name,
        aliases,
        avatar,
        status,
        tags: tags_set.into_iter().collect(),
        birth_date,
        death_date,
        scene_date,
        pov,
        relations,
        events,
        wikilinks,
        tasks,
        word_count,
        properties,
        raw_frontmatter: raw_yaml.map(ToString::to_string),
        body: body.to_string(),
    })
}

pub fn strip_wikilink_brackets(raw: &str) -> String {
    let s = raw.trim();
    if let Some(inner) = s.strip_prefix("[[").and_then(|x| x.strip_suffix("]]")) {
        let before_pipe = inner.split('|').next().unwrap_or(inner);
        let before_hash = before_pipe.split('#').next().unwrap_or(before_pipe);
        before_hash.trim().to_string()
    } else {
        s.to_string()
    }
}

pub fn extract_wikilinks(text: &str) -> Vec<WikiLink> {
    let mut links = Vec::new();
    let mut in_code_fence = false;

    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code_fence = !in_code_fence;
            continue;
        }
        if in_code_fence {
            continue;
        }

        let bytes = line.as_bytes();
        let mut i = 0usize;
        while i + 3 < bytes.len() {
            if bytes[i] == b'[' && bytes[i + 1] == b'[' {
                if let Some(rel_end) = line[i + 2..].find("]]") {
                    let inner = &line[i + 2..i + 2 + rel_end];
                    if !inner.trim().is_empty() && !inner.contains('[') {
                        let (target_part, alias) = match inner.split_once('|') {
                            Some((t, a)) => (t.trim(), Some(a.trim().to_string())),
                            None => (inner.trim(), None),
                        };
                        let (target, heading) = match target_part.split_once('#') {
                            Some((t, h)) => (t.trim().to_string(), Some(h.trim().to_string())),
                            None => (target_part.to_string(), None),
                        };
                        if !target.is_empty() {
                            links.push(WikiLink {
                                target,
                                heading,
                                alias,
                                line: idx + 1,
                            });
                        }
                    }
                    i += 2 + rel_end + 2;
                    continue;
                }
            }
            i += 1;
        }
    }
    links
}

fn extract_yaml_tags(val: &serde_json::Value, out: &mut BTreeSet<String>) {
    match val {
        serde_json::Value::Array(arr) => {
            for item in arr {
                if let Some(s) = item.as_str() {
                    let cleaned = s.trim().trim_start_matches('#');
                    if !cleaned.is_empty() {
                        out.insert(cleaned.to_string());
                    }
                }
            }
        }
        serde_json::Value::String(s) => {
            for part in s.split(|c: char| c == ',' || c.is_whitespace()) {
                let cleaned = part.trim().trim_start_matches('#');
                if !cleaned.is_empty() {
                    out.insert(cleaned.to_string());
                }
            }
        }
        _ => {}
    }
}

fn extract_inline_tags(body: &str, out: &mut BTreeSet<String>) {
    let mut in_code_fence = false;
    for line in body.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code_fence = !in_code_fence;
            continue;
        }
        if in_code_fence || trimmed.starts_with('#') && trimmed.chars().take_while(|&c| c == '#').count() <= 6 && trimmed.trim_start_matches('#').starts_with(' ') {
            // Skip Markdown headings while still scanning body text
            if in_code_fence {
                continue;
            }
        }
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0usize;
        while i < chars.len() {
            if chars[i] == '#' {
                let prev_ok = i == 0 || chars[i - 1].is_whitespace() || chars[i - 1] == '(';
                if prev_ok && i + 1 < chars.len() && chars[i + 1].is_alphabetic() {
                    let mut j = i + 1;
                    while j < chars.len()
                        && (chars[j].is_alphanumeric() || chars[j] == '-' || chars[j] == '_' || chars[j] == '/')
                    {
                        j += 1;
                    }
                    let tag: String = chars[i + 1..j].iter().collect();
                    if !tag.is_empty() {
                        out.insert(tag);
                    }
                    i = j;
                    continue;
                }
            }
            i += 1;
        }
    }
}

fn extract_tasks(body: &str) -> Vec<TaskItem> {
    let mut tasks = Vec::new();
    for (idx, line) in body.lines().enumerate() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("- [ ] ").or_else(|| t.strip_prefix("* [ ] ")) {
            tasks.push(TaskItem {
                text: rest.trim().to_string(),
                done: false,
                line: idx + 1,
            });
        } else if let Some(rest) = t
            .strip_prefix("- [x] ")
            .or_else(|| t.strip_prefix("- [X] "))
            .or_else(|| t.strip_prefix("* [x] "))
            .or_else(|| t.strip_prefix("* [X] "))
        {
            tasks.push(TaskItem {
                text: rest.trim().to_string(),
                done: true,
                line: idx + 1,
            });
        }
    }
    tasks
}

/// Counts words excluding internal Obsidian-style `%%...%%` comments.
pub fn count_prose_words(body: &str) -> usize {
    let cleaned = strip_internal_comments(body);
    cleaned.split_whitespace().count()
}

pub fn strip_internal_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("%%") {
        out.push_str(&rest[..start]);
        let after_start = &rest[start + 2..];
        if let Some(end) = after_start.find("%%") {
            rest = &after_start[end + 2..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn extract_first_h1(body: &str) -> Option<String> {
    for line in body.lines() {
        if let Some(rest) = line.trim_start().strip_prefix("# ") {
            let title = rest.trim();
            if !title.is_empty() {
                return Some(title.to_string());
            }
        }
    }
    None
}

fn filename_stem(rel_path: &str) -> String {
    Path::new(rel_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(rel_path)
        .to_string()
}

fn slugify_path(rel_path: &str) -> String {
    rel_path
        .trim_end_matches(".md")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect()
}

fn infer_type_from_path(rel_path: &str) -> String {
    let lower = rel_path.to_ascii_lowercase();
    if lower.contains("character") {
        "character".into()
    } else if lower.contains("location") || lower.contains("place") {
        "location".into()
    } else if lower.contains("faction") || lower.contains("group") {
        "faction".into()
    } else if lower.contains("item") || lower.contains("artifact") {
        "item".into()
    } else if lower.contains("species") || lower.contains("race") {
        "species".into()
    } else if lower.contains("deit") {
        "deity".into()
    } else if lower.contains("creature") {
        "creature".into()
    } else if lower.contains("scene") || lower.contains("manuscript") {
        "scene".into()
    } else {
        "note".into()
    }
}

fn value_as_string(val: Option<&serde_json::Value>) -> Option<String> {
    match val? {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_patch_preserves_body_bytes() {
        let original = "---\nid: char_aria\ntype: character\nname: Aria Vance\nstatus: alive\n---\n\n# Aria Vance\n\nBody with [[Kael Thorne|Kael]] and #protagonist.\n\n- [ ] Find [[Sunshard Blade]]\n";
        let patched = patch_frontmatter_key(
            original,
            "status",
            serde_yaml::Value::String("missing".to_string()),
        )
        .unwrap();

        let (_, orig_body) = split_frontmatter(original);
        let (_, new_body) = split_frontmatter(&patched);
        assert_eq!(orig_body, new_body);

        let doc = parse_document("Entities/Characters/aria.md", &patched).unwrap();
        assert_eq!(doc.status.as_deref(), Some("missing"));
        assert_eq!(doc.name, "Aria Vance");
        assert_eq!(doc.wikilinks.len(), 2);
        assert_eq!(doc.tasks.len(), 1);
        assert!(doc.tags.contains(&"protagonist".to_string()));
    }
}
