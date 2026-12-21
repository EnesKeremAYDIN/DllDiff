use crate::core::models::{FileInfo, Report, Summary};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: String,
    pub timestamp: u64,
    pub old: FileInfo,
    pub new: FileInfo,
    pub summary: Summary,
}
#[derive(Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub total_analyses: u64,
    pub theme: Theme,
    pub history: Vec<HistoryItem>,
}
fn root() -> Option<PathBuf> {
    #[cfg(feature = "screenshots")]
    if let Some(p) = std::env::var_os("DLLDIFF_DATA_DIR") {
        return Some(PathBuf::from(p));
    }
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("DllDiff"))
}
pub fn load() -> State {
    root()
        .and_then(|p| std::fs::read(p.join("state.json")).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
pub fn save(state: &State) -> Result<(), String> {
    let p = root().ok_or("Local application data directory unavailable")?;
    std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec_pretty(state).map_err(|e| e.to_string())?;
    std::fs::write(p.join("state.json"), bytes).map_err(|e| e.to_string())
}
pub fn store_report(report: &Report) -> Result<HistoryItem, String> {
    let root = root().ok_or("Local application data directory unavailable")?;
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos()
        .to_string();
    let bytes = serde_json::to_vec(report).map_err(|e| e.to_string())?;
    std::fs::write(root.join(format!("{id}.json")), bytes).map_err(|e| e.to_string())?;
    Ok(HistoryItem {
        id,
        timestamp: report.timestamp_unix_seconds,
        old: report.old.clone(),
        new: report.new.clone(),
        summary: report.summary.clone(),
    })
}
pub fn add_history(state: &mut State, item: HistoryItem) -> Result<(), String> {
    state.total_analyses = state.total_analyses.saturating_add(1);
    state.history.insert(0, item);
    let removed = if state.history.len() > 20 {
        state.history.split_off(20)
    } else {
        Vec::new()
    };
    save(state)?;
    if let Some(root) = root() {
        for item in removed {
            if valid_id(&item.id) {
                let _ = std::fs::remove_file(root.join(format!("{}.json", item.id)));
            }
        }
    }
    Ok(())
}
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}
pub fn report(id: &str) -> Result<Report, String> {
    if !valid_id(id) {
        return Err("Invalid history identifier".into());
    }
    let p = root().ok_or("Local application data directory unavailable")?;
    let b = std::fs::read(p.join(format!("{id}.json"))).map_err(|e| e.to_string())?;
    serde_json::from_slice(&b).map_err(|e| e.to_string())
}
pub fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
