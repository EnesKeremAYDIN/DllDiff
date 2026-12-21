use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Architecture {
    X86,
    X64,
    Arm64,
    Other(u16),
}
impl std::fmt::Display for Architecture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::X86 => write!(f, "x86"),
            Self::X64 => write!(f, "x64"),
            Self::Arm64 => write!(f, "ARM64"),
            Self::Other(n) => write!(f, "Unknown (0x{n:04X})"),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub name: String,
    pub virtual_address: u32,
    pub virtual_size: u32,
    pub raw_size: u32,
    pub raw_offset: u32,
    pub characteristics: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeHeaders {
    pub dos_magic: u16,
    pub pe_offset: u32,
    pub signature: u32,
    pub machine: u16,
    pub coff_timestamp: u32,
    pub coff_characteristics: u16,
    pub optional_magic: u16,
    pub image_base: u64,
    pub entry_point: u32,
    pub subsystem: u16,
    pub dll_characteristics: u16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileInfo {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub architecture: Architecture,
    pub pe_format: String,
    pub is_dll: bool,
    pub sections: Vec<Section>,
    pub headers: PeHeaders,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Export {
    pub ordinal: u32,
    pub names: BTreeSet<String>,
    pub rva: u32,
    pub forwarder: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ImportSymbol {
    Library,
    Name(String),
    Ordinal(u16),
    Unresolved(String),
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Import {
    pub library: String,
    pub symbol: ImportSymbol,
    pub delay: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Image {
    pub info: FileInfo,
    pub exports: Vec<Export>,
    pub imports: Vec<Import>,
    pub warnings: Vec<String>,
    pub exports_complete: bool,
    pub imports_complete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Added,
    Removed,
    Changed,
    Unchanged,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChangeKind {
    Added,
    Removed,
    OrdinalChanged,
    ForwarderChanged,
    AliasChanged,
    ImportChanged,
    ArchitectureChanged,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportChange {
    pub key: String,
    pub status: Status,
    pub kinds: Vec<ChangeKind>,
    pub old: Option<Export>,
    pub new: Option<Export>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportChange {
    pub import: Import,
    pub status: Status,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Risk {
    pub level: RiskLevel,
    pub kind: ChangeKind,
    pub subject: String,
    pub explanation: String,
    pub rationale: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Summary {
    pub added: usize,
    pub removed: usize,
    pub changed: usize,
    pub unchanged: usize,
    pub high_risk: usize,
    pub medium_risk: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub schema_version: u32,
    pub tool: String,
    pub tool_version: String,
    pub timestamp_unix_seconds: u64,
    pub old: FileInfo,
    pub new: FileInfo,
    pub summary: Summary,
    pub exports: Vec<ExportChange>,
    pub imports: Vec<ImportChange>,
    pub risks: Vec<Risk>,
    pub warnings: Vec<String>,
}
