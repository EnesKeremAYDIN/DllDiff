use super::{errors::AnalysisError, models::Report};
use std::path::Path;

pub fn save(report: &Report, path: &Path) -> Result<(), AnalysisError> {
    let bytes =
        serde_json::to_vec_pretty(report).map_err(|e| AnalysisError::Report(e.to_string()))?;
    std::fs::write(path, bytes).map_err(|e| AnalysisError::Report(e.to_string()))
}
