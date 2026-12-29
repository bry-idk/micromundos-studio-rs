use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::state::SnapshotData;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedPreset {
    pub id: String,
    pub name: String,
    pub created_at: u64,
    pub data: SnapshotData,
}

#[derive(Debug, Serialize, Deserialize)]
struct PresetEnvelope {
    version: u32,
    presets: Vec<SavedPreset>,
}

pub fn create_preset_record(name: &str, data: SnapshotData) -> SavedPreset {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let trimmed = name.trim();
    SavedPreset {
        id: format!("p-{ts}"),
        name: if trimmed.is_empty() {
            "ESTILO".to_string()
        } else {
            trimmed.chars().take(48).collect()
        },
        created_at: ts,
        data,
    }
}

pub fn load_presets(storage_dir: &Path) -> Vec<SavedPreset> {
    let path = storage_dir.join("presets.json");
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    parse_presets_json(&raw).unwrap_or_default()
}

pub fn save_presets(storage_dir: &Path, list: &[SavedPreset]) -> Result<PathBuf, String> {
    std::fs::create_dir_all(storage_dir).map_err(|e| format!("mkdir: {e}"))?;
    let path = storage_dir.join("presets.json");
    let env = PresetEnvelope {
        version: 3,
        presets: list.iter().take(24).cloned().collect(),
    };
    let json = serde_json::to_string_pretty(&env).map_err(|e| format!("json: {e}"))?;
    std::fs::write(&path, json).map_err(|e| format!("write: {e}"))?;
    Ok(path)
}

pub fn parse_presets_json(raw: &str) -> Option<Vec<SavedPreset>> {
    if let Ok(env) = serde_json::from_str::<PresetEnvelope>(raw) {
        return Some(env.presets);
    }
    serde_json::from_str::<Vec<SavedPreset>>(raw).ok()
}

pub fn export_presets_file(export_dir: &Path, list: &[SavedPreset]) -> Result<PathBuf, String> {
    std::fs::create_dir_all(export_dir).map_err(|e| format!("mkdir: {e}"))?;
    let path = export_dir.join("micromundos-v3-presets.json");
    let env = PresetEnvelope {
        version: 3,
        presets: list.to_vec(),
    };
    let json = serde_json::to_string_pretty(&env).map_err(|e| format!("json: {e}"))?;
    std::fs::write(&path, json).map_err(|e| format!("write: {e}"))?;
    Ok(path)
}
