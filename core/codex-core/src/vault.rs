use crate::chronology::CustomCalendarConfig;
use crate::error::Result;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultConfig {
    pub name: String,
    #[serde(default = "default_preset")]
    pub workspace_preset: String,
    #[serde(default)]
    pub calendar: CustomCalendarConfig,
    #[serde(default = "default_max_snapshots")]
    pub max_snapshots_per_file: usize,
}

fn default_preset() -> String {
    "hybrid".to_string()
}

fn default_max_snapshots() -> usize {
    15
}

impl Default for VaultConfig {
    fn default() -> Self {
        Self {
            name: "Untitled Vault".into(),
            workspace_preset: default_preset(),
            calendar: CustomCalendarConfig::default(),
            max_snapshots_per_file: default_max_snapshots(),
        }
    }
}

pub fn load_vault_config(vault_root: &Path) -> Result<VaultConfig> {
    let cfg_path = vault_root.join(".codex").join("vault.yaml");
    if cfg_path.is_file() {
        let raw = fs::read_to_string(cfg_path)?;
        Ok(serde_yaml::from_str(&raw)?)
    } else {
        let name = vault_root
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Codex Vault")
            .to_string();
        Ok(VaultConfig {
            name,
            ..VaultConfig::default()
        })
    }
}

/// Atomically writes bytes to `target` using a sibling temp file + sync + rename.
/// Prevents half-written files on sudden app kills or power loss.
pub fn atomic_write(target: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let file_name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let tmp_path = target.with_file_name(format!(".{file_name}.codex-tmp-{nanos}"));

    {
        let mut f = fs::File::create(&tmp_path)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp_path, target)?;
    Ok(())
}

/// Saves a note/entity atomically while recording a rolling gzip snapshot of the previous version
/// under `.codex/snapshots/`.
pub fn save_document_with_snapshot(
    vault_root: &Path,
    rel_path: &str,
    new_content: &str,
    max_snapshots: usize,
) -> Result<Option<PathBuf>> {
    let abs_path = vault_root.join(rel_path);
    let mut snapshot_created = None;

    if abs_path.is_file() && max_snapshots > 0 {
        let existing = fs::read(&abs_path)?;
        if existing.as_slice() != new_content.as_bytes() {
            let safe_key = rel_path.replace(['/', '\\'], "__");
            let snap_dir = vault_root.join(".codex").join("snapshots").join(&safe_key);
            fs::create_dir_all(&snap_dir)?;

            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let snap_path = snap_dir.join(format!("{ts}.md.gz"));

            let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
            encoder.write_all(&existing)?;
            let compressed = encoder.finish()?;
            atomic_write(&snap_path, &compressed)?;
            snapshot_created = Some(snap_path);

            // Prune oldest snapshots beyond max_snapshots.
            let mut entries: Vec<PathBuf> = fs::read_dir(&snap_dir)?
                .filter_map(|e| e.ok().map(|x| x.path()))
                .collect();
            entries.sort();
            if entries.len() > max_snapshots {
                for old in &entries[..entries.len() - max_snapshots] {
                    let _ = fs::remove_file(old);
                }
            }
        }
    }

    atomic_write(&abs_path, new_content.as_bytes())?;
    Ok(snapshot_created)
}

/// Restores the UTF-8 contents of a gzipped point-in-time snapshot.
pub fn read_snapshot(snapshot_path: &Path) -> Result<String> {
    let compressed = fs::read(snapshot_path)?;
    let mut decoder = GzDecoder::new(compressed.as_slice());
    let mut out = String::new();
    decoder.read_to_string(&mut out)?;
    Ok(out)
}
