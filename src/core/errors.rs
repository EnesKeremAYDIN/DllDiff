use thiserror::Error;

#[derive(Debug, Error)]
pub enum AnalysisError {
    #[error("Cannot read {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("File exceeds the {0} MiB safety limit")]
    TooLarge(u64),
    #[error("Invalid or unsupported PE: {0}")]
    InvalidPe(String),
    #[error("Expected a Windows DLL image")]
    NotDll,
    #[error("Cannot write report: {0}")]
    Report(String),
    #[error("Analysis cancelled")]
    Cancelled,
}
