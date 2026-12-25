use crate::error::Result;
use crate::index::entity_match_keys;
use crate::model::ParsedDocument;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Custom calendar configuration supporting real Gregorian or fantasy/sci-fi eras.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomCalendarConfig {
    pub name: String,
    #[serde(default = "default_eras")]
    pub eras: Vec<EraSpec>,
    #[serde(default = "default_months_per_year")]
    pub months_per_year: u32,
    #[serde(default = "default_days_per_month")]
    pub days_per_month: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EraSpec {
    pub code: String,
    pub label: String,
    /// Offset in years added to normalize era dates onto a single linear chronology.
    pub year_offset: i64,
}

fn default_eras() -> Vec<EraSpec> {
    vec![
        EraSpec {
            code: "BC".into(),
            label: "Before Common Era".into(),
            year_offset: -10_000,
        },
        EraSpec {
            code: "AD".into(),
            label: "Common Era".into(),
            year_offset: 0,
        },
    ]
}

fn default_months_per_year() -> u32 {
    12
}

fn default_days_per_month() -> u32 {
    30
}

impl Default for CustomCalendarConfig {
    fn default() -> Self {
        Self {
            name: "Standard Calendar".into(),
            eras: default_eras(),
            months_per_year: default_months_per_year(),
            days_per_month: default_days_per_month(),
        }
    }
}

/// Comparable normalized date coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CalendarCoord {
    pub normalized_year: i64,
    pub month: u32,
    pub day: u32,
    pub fuzzy: bool,
}

impl CustomCalendarConfig {
    /// Parses dates like `3A-409-11-02`, `~3A-400`, `2026-05-14`, or `-44-03-15`.
    pub fn parse_date(&self, raw: &str) -> Option<CalendarCoord> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        let (fuzzy, s) = if let Some(rest) = trimmed.strip_prefix('~') {
            (true, rest.trim())
        } else {
            (false, trimmed)
        };

        // Check if string begins with an era code like "3A-409-11-02" or "3A 409".
        for era in &self.eras {
            if let Some(after) = s
                .strip_prefix(&format!("{}-", era.code))
                .or_else(|| s.strip_prefix(&format!("{} ", era.code)))
            {
                let (y, m, d) = parse_ymd_tuple(after)?;
                return Some(CalendarCoord {
                    normalized_year: era.year_offset + y,
                    month: m,
                    day: d,
                    fuzzy,
                });
            }
        }

        // Standard signed YYYY[-MM[-DD]]
        let (y, m, d) = parse_ymd_tuple(s)?;
        Some(CalendarCoord {
            normalized_year: y,
            month: m,
            day: d,
            fuzzy,
        })
    }

    pub fn age_years(&self, birth_raw: &str, at_raw: &str) -> Option<i64> {
        let b = self.parse_date(birth_raw)?;
        let a = self.parse_date(at_raw)?;
        let mut years = a.normalized_year - b.normalized_year;
        if (a.month, a.day) < (b.month, b.day) {
            years -= 1;
        }
        Some(years)
    }
}

fn parse_ymd_tuple(s: &str) -> Option<(i64, u32, u32)> {
    let (neg, body) = if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else {
        (false, s)
    };
    let parts: Vec<&str> = body.split('-').collect();
    let year: i64 = parts.first()?.trim().parse().ok()?;
    let signed_year = if neg { -year } else { year };
    let month: u32 = parts.get(1).and_then(|p| p.trim().parse().ok()).unwrap_or(1);
    let day: u32 = parts.get(2).and_then(|p| p.trim().parse().ok()).unwrap_or(1);
    Some((signed_year, month, day))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEntry {
    pub raw_date: String,
    pub sort_key: i64,
    pub fuzzy: bool,
    pub title: String,
    pub kind: String,
    pub track: String,
    pub entity_id: String,
    pub entity_name: String,
    pub scene_ref: Option<String>,
}

/// Decoupled Narrative Order (Reading Order: Book -> Acts -> Chapters -> Scene IDs).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManuscriptOutline {
    pub title: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub acts: Vec<OutlineAct>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutlineAct {
    pub title: String,
    #[serde(default)]
    pub chapters: Vec<OutlineChapter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutlineChapter {
    pub title: String,
    #[serde(default)]
    pub scenes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LintSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContinuityIssue {
    pub severity: LintSeverity,
    pub code: String,
    pub entity_id: String,
    pub entity_name: String,
    pub message: String,
}

pub fn load_outline(path: &Path) -> Result<ManuscriptOutline> {
    let raw = fs::read_to_string(path)?;
    Ok(serde_yaml::from_str(&raw)?)
}

/// Builds the auto-aggregated, multi-track **In-World Lore Timeline** completely independent
/// of narrative reading order.
pub fn build_lore_timeline(
    docs: &[ParsedDocument],
    calendar: &CustomCalendarConfig,
) -> Vec<TimelineEntry> {
    let mut entries = Vec::new();

    for doc in docs {
        if let Some(b) = &doc.birth_date {
            if let Some(coord) = calendar.parse_date(b) {
                entries.push(TimelineEntry {
                    raw_date: b.clone(),
                    sort_key: to_sort_key(coord, calendar),
                    fuzzy: coord.fuzzy,
                    title: format!("Birth of {}", doc.name),
                    kind: "birth".into(),
                    track: doc.entity_type.clone(),
                    entity_id: doc.id.clone(),
                    entity_name: doc.name.clone(),
                    scene_ref: None,
                });
            }
        }
        if let Some(d) = &doc.death_date {
            if let Some(coord) = calendar.parse_date(d) {
                entries.push(TimelineEntry {
                    raw_date: d.clone(),
                    sort_key: to_sort_key(coord, calendar),
                    fuzzy: coord.fuzzy,
                    title: format!("Death of {}", doc.name),
                    kind: "death".into(),
                    track: doc.entity_type.clone(),
                    entity_id: doc.id.clone(),
                    entity_name: doc.name.clone(),
                    scene_ref: None,
                });
            }
        }
        if doc.entity_type == "scene" {
            if let Some(sd) = &doc.scene_date {
                if let Some(coord) = calendar.parse_date(sd) {
                    entries.push(TimelineEntry {
                        raw_date: sd.clone(),
                        sort_key: to_sort_key(coord, calendar),
                        fuzzy: coord.fuzzy,
                        title: doc.name.clone(),
                        kind: "scene".into(),
                        track: doc.pov.clone().unwrap_or_else(|| "Main Plot".into()),
                        entity_id: doc.id.clone(),
                        entity_name: doc.name.clone(),
                        scene_ref: Some(doc.id.clone()),
                    });
                }
            }
        }
        for ev in &doc.events {
            if let Some(coord) = calendar.parse_date(&ev.date) {
                entries.push(TimelineEntry {
                    raw_date: ev.date.clone(),
                    sort_key: to_sort_key(coord, calendar),
                    fuzzy: coord.fuzzy,
                    title: ev.title.clone(),
                    kind: "event".into(),
                    track: ev.track.clone().unwrap_or_else(|| doc.name.clone()),
                    entity_id: doc.id.clone(),
                    entity_name: doc.name.clone(),
                    scene_ref: ev.scene.clone(),
                });
            }
        }
    }

    entries.sort_by_key(|e| (e.sort_key, e.title.clone()));
    entries
}

/// Automated Continuity Linter: detects temporal paradoxes (dead/unborn characters in scenes),
/// invalid birth/death spans, and broken `[[wikilinks]]`.
pub fn run_continuity_linter(
    docs: &[ParsedDocument],
    calendar: &CustomCalendarConfig,
) -> Vec<ContinuityIssue> {
    let mut issues = Vec::new();
    let mut lookup: HashMap<String, &ParsedDocument> = HashMap::new();
    for doc in docs {
        for key in entity_match_keys(doc) {
            if !key.is_empty() {
                lookup.insert(key, doc);
            }
        }
    }

    for doc in docs {
        // 1. Birth after death check
        if let (Some(b), Some(d)) = (&doc.birth_date, &doc.death_date) {
            if let (Some(bc), Some(dc)) = (calendar.parse_date(b), calendar.parse_date(d)) {
                if dc < bc {
                    issues.push(ContinuityIssue {
                        severity: LintSeverity::Error,
                        code: "DEATH_BEFORE_BIRTH".into(),
                        entity_id: doc.id.clone(),
                        entity_name: doc.name.clone(),
                        message: format!(
                            "{} has death_date ({d}) earlier than birth_date ({b}).",
                            doc.name
                        ),
                    });
                }
            }
        }

        // 2. Broken wikilinks check
        for wl in &doc.wikilinks {
            if !lookup.contains_key(&wl.target.to_ascii_lowercase()) {
                issues.push(ContinuityIssue {
                    severity: LintSeverity::Warning,
                    code: "BROKEN_WIKILINK".into(),
                    entity_id: doc.id.clone(),
                    entity_name: doc.name.clone(),
                    message: format!(
                        "Line {}: [[{}]] does not match any entity, alias, or note.",
                        wl.line, wl.target
                    ),
                });
            }
        }

        // 3. Scene temporal paradox checks (POV & linked characters)
        if doc.entity_type == "scene" {
            if let Some(scene_date_str) = &doc.scene_date {
                if let Some(scene_coord) = calendar.parse_date(scene_date_str) {
                    let mut referenced_chars: Vec<&ParsedDocument> = Vec::new();
                    if let Some(pov_name) = &doc.pov {
                        if let Some(c) = lookup.get(&pov_name.to_ascii_lowercase()) {
                            referenced_chars.push(c);
                        }
                    }
                    for wl in &doc.wikilinks {
                        if let Some(c) = lookup.get(&wl.target.to_ascii_lowercase()) {
                            if c.entity_type == "character"
                                && !referenced_chars.iter().any(|x| x.id == c.id)
                            {
                                referenced_chars.push(c);
                            }
                        }
                    }

                    for ch in referenced_chars {
                        if let Some(b) = &ch.birth_date {
                            if let Some(bc) = calendar.parse_date(b) {
                                if scene_coord < bc {
                                    issues.push(ContinuityIssue {
                                        severity: LintSeverity::Error,
                                        code: "CHARACTER_UNBORN_IN_SCENE".into(),
                                        entity_id: doc.id.clone(),
                                        entity_name: doc.name.clone(),
                                        message: format!(
                                            "{} appears in '{}' ({scene_date_str}) before their birth ({b}).",
                                            ch.name, doc.name
                                        ),
                                    });
                                }
                            }
                        }
                        if let Some(d) = &ch.death_date {
                            if let Some(dc) = calendar.parse_date(d) {
                                if scene_coord > dc {
                                    issues.push(ContinuityIssue {
                                        severity: LintSeverity::Error,
                                        code: "CHARACTER_DECEASED_IN_SCENE".into(),
                                        entity_id: doc.id.clone(),
                                        entity_name: doc.name.clone(),
                                        message: format!(
                                            "{} appears in '{}' ({scene_date_str}) after their death ({d}).",
                                            ch.name, doc.name
                                        ),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    issues
}

fn to_sort_key(c: CalendarCoord, cal: &CustomCalendarConfig) -> i64 {
    let mpy = cal.months_per_year.max(1) as i64;
    let dpm = cal.days_per_month.max(1) as i64;
    c.normalized_year * mpy * dpm + (c.month as i64) * dpm + (c.day as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_document;

    #[test]
    fn linter_catches_deceased_character_in_scene() {
        let cal = CustomCalendarConfig {
            name: "Aether Calendar".into(),
            eras: vec![EraSpec {
                code: "3A".into(),
                label: "Third Age".into(),
                year_offset: 3000,
            }],
            months_per_year: 12,
            days_per_month: 30,
        };

        let ch = parse_document(
            "Entities/Characters/kael.md",
            "---\nid: kael\ntype: character\nname: Kael Thorne\nbirth_date: 3A-365-01-01\ndeath_date: 3A-409-10-01\n---\n# Kael\n",
        )
        .unwrap();
        let sc = parse_document(
            "Manuscript/Scenes/epilogue.md",
            "---\nid: s_epi\ntype: scene\nname: Epilogue\nscene_date: 3A-410-02-15\n---\n[[Kael Thorne]] steps into the hall.\n",
        )
        .unwrap();

        let issues = run_continuity_linter(&[ch, sc], &cal);
        assert!(issues
            .iter()
            .any(|i| i.code == "CHARACTER_DECEASED_IN_SCENE"));
        assert_eq!(cal.age_years("3A-365-01-01", "3A-409-10-01"), Some(44));
    }
}
