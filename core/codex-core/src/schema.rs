use crate::error::Result;
use crate::model::ParsedDocument;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    ShortText,
    LongText,
    MarkdownSection,
    Number,
    StatBar,
    SingleSelect,
    MultiSelect,
    EntityRef,
    CalendarDate,
    ImageGallery,
    Toggle,
    Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaField {
    pub key: String,
    pub label: String,
    pub kind: FieldKind,
    #[serde(default)]
    pub section: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub target_type: Option<String>,
    #[serde(default)]
    pub default_value: Option<serde_json::Value>,
}

/// Open, forkable `.schema.yaml` definition powering Sheet Mode and Template Builder.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySchema {
    pub id: String,
    pub title: String,
    pub entity_type: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub accent_hex: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub fields: Vec<SchemaField>,
    #[serde(default)]
    pub default_sections: Vec<String>,
}

/// Non-destructive view model produced by overlaying an `EntitySchema` onto a `ParsedDocument`.
/// Unknown YAML keys are never dropped—they appear in `extra_properties`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedSheet {
    pub entity_id: String,
    pub schema_id: String,
    pub fields: Vec<ResolvedFieldValue>,
    pub extra_properties: BTreeMap<String, serde_json::Value>,
    pub missing_required: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedFieldValue {
    pub field: SchemaField,
    pub value: Option<serde_json::Value>,
}

pub fn load_vault_schemas(vault_root: &Path) -> Result<BTreeMap<String, EntitySchema>> {
    let mut schemas = builtin_schemas();
    let dir = vault_root.join(".codex").join("schemas");
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.ends_with(".schema.yaml") || name.ends_with(".schema.yml") {
                    let raw = fs::read_to_string(&path)?;
                    let schema: EntitySchema = serde_yaml::from_str(&raw)?;
                    schemas.insert(schema.id.clone(), schema);
                }
            }
        }
    }
    Ok(schemas)
}

/// Fork/save any schema locally into `.codex/schemas/<id>.schema.yaml` so users can customize
/// built-in or downloaded community templates freely.
pub fn save_schema(vault_root: &Path, schema: &EntitySchema) -> Result<std::path::PathBuf> {
    let dir = vault_root.join(".codex").join("schemas");
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.schema.yaml", schema.id));
    let yaml = serde_yaml::to_string(schema)?;
    crate::vault::atomic_write(&path, yaml.as_bytes())?;
    Ok(path)
}

pub fn overlay_schema(doc: &ParsedDocument, schema: &EntitySchema) -> ResolvedSheet {
    let mut known_keys: HashSet<&str> = [
        "id",
        "type",
        "schema",
        "name",
        "title",
        "aliases",
        "avatar",
        "tags",
        "relations",
        "events",
    ]
    .into_iter()
    .collect();

    let mut fields = Vec::with_capacity(schema.fields.len());
    let mut missing_required = Vec::new();

    for f in &schema.fields {
        known_keys.insert(f.key.as_str());
        let val = lookup_property(&doc.properties, &f.key).or_else(|| f.default_value.clone());
        if f.required && val.is_none() {
            missing_required.push(f.key.clone());
        }
        fields.push(ResolvedFieldValue {
            field: f.clone(),
            value: val,
        });
    }

    let mut extra_properties = BTreeMap::new();
    for (k, v) in &doc.properties {
        if !known_keys.contains(k.as_str()) && k != "stats" {
            extra_properties.insert(k.clone(), v.clone());
        }
    }

    ResolvedSheet {
        entity_id: doc.id.clone(),
        schema_id: schema.id.clone(),
        fields,
        extra_properties,
        missing_required,
    }
}

fn lookup_property(
    props: &BTreeMap<String, serde_json::Value>,
    key: &str,
) -> Option<serde_json::Value> {
    if let Some(v) = props.get(key) {
        return Some(v.clone());
    }
    if let Some((prefix, nested)) = key.split_once('.') {
        return props.get(prefix)?.get(nested).cloned();
    }
    props.get("stats").and_then(|s| s.get(key)).cloned()
}

pub fn builtin_schemas() -> BTreeMap<String, EntitySchema> {
    let list = vec![
        EntitySchema {
            id: "character".into(),
            title: "Character Sheet".into(),
            entity_type: "character".into(),
            icon: "person".into(),
            accent_hex: "#6750A4".into(),
            description: "Structured protagonist, NPC, or RPG character profile.".into(),
            fields: vec![
                field("status", "Status", FieldKind::SingleSelect, "Identity", false, vec!["alive", "missing", "deceased", "unknown"], None),
                field("stats.role", "Story Role", FieldKind::ShortText, "Identity", false, vec![], None),
                field("stats.faction", "Faction", FieldKind::EntityRef, "Allegiance", false, vec![], Some("faction")),
                field("stats.species", "Species / Race", FieldKind::EntityRef, "Identity", false, vec![], Some("species")),
                field("birth_date", "Birth Date", FieldKind::CalendarDate, "Chronology", false, vec![], None),
                field("death_date", "Death Date", FieldKind::CalendarDate, "Chronology", false, vec![], None),
            ],
            default_sections: vec!["Physical Appearance".into(), "Core Motivation".into(), "Backstory".into(), "Secret Flaw".into()],
        },
        EntitySchema {
            id: "location".into(),
            title: "Location & Realm".into(),
            entity_type: "location".into(),
            icon: "place".into(),
            accent_hex: "#2E7D32".into(),
            description: "Cities, landmarks, regions, and map-pinnable places.".into(),
            fields: vec![
                field("stats.region", "Parent Region", FieldKind::EntityRef, "Geography", false, vec![], Some("location")),
                field("stats.climate", "Climate", FieldKind::ShortText, "Geography", false, vec![], None),
                field("stats.ruler", "Controlling Faction", FieldKind::EntityRef, "Politics", false, vec![], Some("faction")),
                field("stats.map_coords", "Map Coordinates", FieldKind::ShortText, "Geography", false, vec![], None),
            ],
            default_sections: vec!["Overview".into(), "Atmosphere & Senses".into(), "Notable Landmarks".into(), "History".into()],
        },
        EntitySchema {
            id: "faction".into(),
            title: "Faction / Organization".into(),
            entity_type: "faction".into(),
            icon: "groups".into(),
            accent_hex: "#B71C1C".into(),
            description: "Guilds, kingdoms, orders, and political groups.".into(),
            fields: vec![
                field("stats.headquarters", "Headquarters", FieldKind::EntityRef, "Overview", false, vec![], Some("location")),
                field("stats.leader", "Leader", FieldKind::EntityRef, "Leadership", false, vec![], Some("character")),
                field("stats.alignment", "Agenda / Ethos", FieldKind::ShortText, "Overview", false, vec![], None),
            ],
            default_sections: vec!["Charter & Goals".into(), "Hierarchy".into(), "Rivals & Allies".into()],
        },
        EntitySchema {
            id: "scene".into(),
            title: "Manuscript Scene".into(),
            entity_type: "scene".into(),
            icon: "menu_book".into(),
            accent_hex: "#1565C0".into(),
            description: "Narrative scene with decoupled in-world date and POV tracking.".into(),
            fields: vec![
                field("status", "Draft Status", FieldKind::SingleSelect, "Production", false, vec!["outline", "draft", "revised", "final", "cut"], None),
                field("pov", "POV Character", FieldKind::EntityRef, "Narrative", false, vec![], Some("character")),
                field("scene_date", "In-World Date", FieldKind::CalendarDate, "Chronology", false, vec![], None),
                field("stats.location", "Setting", FieldKind::EntityRef, "Narrative", false, vec![], Some("location")),
                field("stats.tension", "Tension (1-10)", FieldKind::StatBar, "Pacing", false, vec![], None),
            ],
            default_sections: vec!["Scene Goal".into(), "Draft".into()],
        },
        EntitySchema {
            id: "item".into(),
            title: "Item / Artifact".into(),
            entity_type: "item".into(),
            icon: "auto_awesome".into(),
            accent_hex: "#E65100".into(),
            description: "Relics, weapons, technology, and key story objects.".into(),
            fields: vec![
                field("stats.owner", "Current Owner", FieldKind::EntityRef, "Provenance", false, vec![], Some("character")),
                field("stats.forged_date", "Created / Forged", FieldKind::CalendarDate, "Provenance", false, vec![], None),
                field("stats.rarity", "Rarity", FieldKind::SingleSelect, "Properties", false, vec!["common", "rare", "legendary", "mythic"], None),
            ],
            default_sections: vec!["Description".into(), "Powers & Cost".into(), "Provenance".into()],
        },
        EntitySchema {
            id: "note".into(),
            title: "Freeform Note".into(),
            entity_type: "note".into(),
            icon: "description".into(),
            accent_hex: "#455A64".into(),
            description: "Classic Obsidian-compatible PKM Markdown note.".into(),
            fields: vec![],
            default_sections: vec![],
        },
    ];

    list.into_iter().map(|s| (s.id.clone(), s)).collect()
}

fn field(
    key: &str,
    label: &str,
    kind: FieldKind,
    section: &str,
    required: bool,
    options: Vec<&str>,
    target_type: Option<&str>,
) -> SchemaField {
    SchemaField {
        key: key.to_string(),
        label: label.to_string(),
        kind,
        section: section.to_string(),
        required,
        options: options.into_iter().map(ToString::to_string).collect(),
        target_type: target_type.map(ToString::to_string),
        default_value: None,
    }
}
