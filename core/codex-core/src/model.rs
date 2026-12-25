use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Supported built-in entity archetypes; users may also define arbitrary custom types.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    Character,
    Location,
    Faction,
    Item,
    Species,
    Deity,
    Creature,
    Scene,
    Chapter,
    Note,
    Custom(String),
}

impl EntityType {
    pub fn from_str_lossy(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "character" => Self::Character,
            "location" | "place" => Self::Location,
            "faction" | "group" => Self::Faction,
            "item" | "artifact" => Self::Item,
            "species" | "race" => Self::Species,
            "deity" | "god" => Self::Deity,
            "creature" | "monster" => Self::Creature,
            "scene" => Self::Scene,
            "chapter" => Self::Chapter,
            "note" | "" => Self::Note,
            other => Self::Custom(other.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Character => "character",
            Self::Location => "location",
            Self::Faction => "faction",
            Self::Item => "item",
            Self::Species => "species",
            Self::Deity => "deity",
            Self::Creature => "creature",
            Self::Scene => "scene",
            Self::Chapter => "chapter",
            Self::Note => "note",
            Self::Custom(s) => s.as_str(),
        }
    }
}

/// A parsed `[[Target#Heading|Display]]` wikilink.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WikiLink {
    pub target: String,
    pub heading: Option<String>,
    pub alias: Option<String>,
    pub line: usize,
}

/// A typed, directional, optionally time-scoped relationship between two entities.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TypedRelation {
    pub target: String,
    pub kind: String,
    #[serde(default)]
    pub span: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// A chronological lore milestone embedded in an entity's frontmatter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EntityEvent {
    pub date: String,
    pub title: String,
    #[serde(default)]
    pub scene: Option<String>,
    #[serde(default)]
    pub track: Option<String>,
}

/// A Markdown task item (`- [ ]` or `- [x]`) extracted for vault-wide task rollup.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskItem {
    pub text: String,
    pub done: bool,
    pub line: usize,
}

/// Complete parsed representation of a single vault `.md` file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedDocument {
    pub id: String,
    pub rel_path: String,
    pub entity_type: String,
    pub schema: Option<String>,
    pub name: String,
    pub aliases: Vec<String>,
    pub avatar: Option<String>,
    pub status: Option<String>,
    pub tags: Vec<String>,
    pub birth_date: Option<String>,
    pub death_date: Option<String>,
    pub scene_date: Option<String>,
    pub pov: Option<String>,
    pub relations: Vec<TypedRelation>,
    pub events: Vec<EntityEvent>,
    pub wikilinks: Vec<WikiLink>,
    pub tasks: Vec<TaskItem>,
    pub word_count: usize,
    /// All frontmatter properties preserved for lossless Sheet Mode editing.
    pub properties: BTreeMap<String, serde_json::Value>,
    /// Exact raw YAML frontmatter block (without surrounding `---` delimiters).
    pub raw_frontmatter: Option<String>,
    /// Exact raw Markdown body preserved byte-for-byte.
    pub body: String,
}

/// Summary projection returned by fast SQLite/FTS5 queries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySummary {
    pub id: String,
    pub rel_path: String,
    pub entity_type: String,
    pub name: String,
    pub avatar: Option<String>,
    pub status: Option<String>,
    pub word_count: usize,
    pub tags: Vec<String>,
    pub snippet: Option<String>,
}

/// Vault-wide high-level stats.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultStats {
    pub total_documents: usize,
    pub total_words: usize,
    pub total_links: usize,
    pub total_relations: usize,
    pub total_events: usize,
    pub total_tasks_open: usize,
    pub total_tasks_done: usize,
    pub by_type: BTreeMap<String, usize>,
}
