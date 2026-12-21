use super::{errors::AnalysisError, hashing::sha256, models::*};
use goblin::pe::header::Header;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Read,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

pub const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_ENTRIES: usize = 65_536;
const MAX_STRING: usize = 4096;
type ParseResult<T> = Result<T, String>;

struct Reader<'a> {
    bytes: &'a [u8],
    sections: Vec<Section>,
    raw_starts: Vec<u32>,
    headers: u32,
    directories: Vec<(u32, u32)>,
    is_64: bool,
    image_base: u64,
    pe_headers: PeHeaders,
}
fn bytes_at(b: &[u8], offset: usize, len: usize) -> ParseResult<&[u8]> {
    b.get(offset..offset.checked_add(len).ok_or("Offset overflow")?)
        .ok_or_else(|| "Truncated data".into())
}
fn u16_at(b: &[u8], o: usize) -> ParseResult<u16> {
    Ok(u16::from_le_bytes(
        bytes_at(b, o, 2)?.try_into().map_err(|_| "Invalid u16")?,
    ))
}
fn u32_at(b: &[u8], o: usize) -> ParseResult<u32> {
    Ok(u32::from_le_bytes(
        bytes_at(b, o, 4)?.try_into().map_err(|_| "Invalid u32")?,
    ))
}
fn u64_at(b: &[u8], o: usize) -> ParseResult<u64> {
    Ok(u64::from_le_bytes(
        bytes_at(b, o, 8)?.try_into().map_err(|_| "Invalid u64")?,
    ))
}
fn plus(rva: u32, n: usize) -> ParseResult<u32> {
    rva.checked_add(u32::try_from(n).map_err(|_| "RVA overflow")?)
        .ok_or_else(|| "RVA overflow".into())
}
impl<'a> Reader<'a> {
    fn new(b: &'a [u8]) -> ParseResult<(Self, Architecture, String, bool)> {
        let h = Header::parse(b).map_err(|e| e.to_string())?;
        if h.signature != 0x4550 {
            return Err("Invalid PE signature".into());
        }
        let pe = u32_at(b, 0x3c)? as usize;
        let coff = pe.checked_add(4).ok_or("Header overflow")?;
        let machine = h.coff_header.machine;
        let arch = match machine {
            0x14c => Architecture::X86,
            0x8664 => Architecture::X64,
            0xaa64 => Architecture::Arm64,
            x => Architecture::Other(x),
        };
        let is_dll = h.coff_header.characteristics & 0x2000 != 0;
        let opt = coff.checked_add(20).ok_or("Header overflow")?;
        let opt_len = h.coff_header.size_of_optional_header as usize;
        let optional = bytes_at(b, opt, opt_len)?;
        let (is_64, dir_offset, format, image_base) = match u16_at(optional, 0)? {
            0x10b => (false, 96, "PE32", u32_at(optional, 28)? as u64),
            0x20b => (true, 112, "PE32+", u64_at(optional, 24)?),
            _ => return Err("Unsupported optional header".into()),
        };
        let pe_headers = PeHeaders {
            dos_magic: u16_at(b, 0)?,
            pe_offset: pe as u32,
            signature: h.signature,
            machine,
            coff_timestamp: u32_at(b, coff + 4)?,
            coff_characteristics: h.coff_header.characteristics,
            optional_magic: u16_at(optional, 0)?,
            image_base,
            entry_point: u32_at(optional, 16)?,
            subsystem: u16_at(optional, 68)?,
            dll_characteristics: u16_at(optional, 70)?,
        };
        let headers = u32_at(optional, 60)?;
        let dir_count = u32_at(optional, dir_offset - 4)? as usize;
        let mut directories = Vec::new();
        for i in 0..dir_count.min(16) {
            directories.push((
                u32_at(optional, dir_offset + i * 8)?,
                u32_at(optional, dir_offset + i * 8 + 4)?,
            ));
        }
        let count = h.coff_header.number_of_sections as usize;
        if count > 96 {
            return Err("Too many sections".into());
        }
        let start = opt.checked_add(opt_len).ok_or("Section offset overflow")?;
        let mut sections = Vec::new();
        let mut raw_starts = Vec::new();
        for i in 0..count {
            let s = bytes_at(b, start + i * 40, 40)?;
            let name = String::from_utf8_lossy(&s[..8])
                .trim_end_matches('\0')
                .to_string();
            let virtual_size = u32_at(s, 8)?;
            let virtual_address = u32_at(s, 12)?;
            let raw_size = u32_at(s, 16)?;
            let raw_start = u32_at(s, 20)?;
            if raw_size > 0 {
                bytes_at(b, raw_start as usize, raw_size as usize)?;
            }
            raw_starts.push(raw_start);
            sections.push(Section {
                name,
                virtual_address,
                virtual_size,
                raw_size,
                raw_offset: raw_start,
                characteristics: u32_at(s, 36)?,
            });
        }
        Ok((
            Self {
                bytes: b,
                sections,
                headers,
                directories,
                is_64,
                image_base,
                pe_headers,
                raw_starts,
            },
            arch,
            format.into(),
            is_dll,
        ))
    }
    fn mapped(&self, rva: u32) -> ParseResult<&'a [u8]> {
        let mut match_offset = None;
        if rva < self.headers {
            let end = (self.headers as usize).min(self.bytes.len());
            if (rva as usize) < end {
                match_offset = Some((rva as usize, end));
            }
        }
        for (s, raw) in self.sections.iter().zip(&self.raw_starts) {
            if let Some(delta) = rva.checked_sub(s.virtual_address)
                && delta < s.raw_size
            {
                let start = (*raw as usize)
                    .checked_add(delta as usize)
                    .ok_or("Raw offset overflow")?;
                let end = (*raw as usize)
                    .checked_add(s.raw_size as usize)
                    .ok_or("Raw end overflow")?;
                if match_offset.is_some() {
                    return Err("Ambiguous overlapping RVA mapping".into());
                }
                match_offset = Some((start, end));
            }
        }
        let (start, end) = match_offset.ok_or_else(|| format!("Unmapped RVA 0x{rva:X}"))?;
        self.bytes
            .get(start..end)
            .ok_or_else(|| "RVA outside file".into())
    }
    fn at(&self, rva: u32, len: usize) -> ParseResult<&'a [u8]> {
        bytes_at(self.mapped(rva)?, 0, len)
    }
    fn word(&self, rva: u32) -> ParseResult<u16> {
        u16_at(self.at(rva, 2)?, 0)
    }
    fn dword(&self, rva: u32) -> ParseResult<u32> {
        u32_at(self.at(rva, 4)?, 0)
    }
    fn string(&self, rva: u32) -> ParseResult<String> {
        let s = self.mapped(rva)?;
        let len = s
            .iter()
            .take(MAX_STRING)
            .position(|c| *c == 0)
            .ok_or("Unterminated or oversized string")?;
        let raw = &s[..len];
        if !raw.is_ascii() || raw.is_empty() {
            return Err("Invalid PE name".into());
        }
        Ok(String::from_utf8_lossy(raw).into_owned())
    }
    fn directory(&self, i: usize) -> ParseResult<Option<(u32, u32)>> {
        match self.directories.get(i).copied().unwrap_or((0, 0)) {
            (0, 0) => Ok(None),
            (0, _) | (_, 0) => Err("Incomplete data directory".into()),
            (r, s) => {
                r.checked_add(s).ok_or("Directory overflow")?;
                Ok(Some((r, s)))
            }
        }
    }
    fn exports(&self) -> ParseResult<Vec<Export>> {
        let Some((rva, size)) = self.directory(0)? else {
            return Ok(Vec::new());
        };
        if size < 40 {
            return Err("Export directory too small".into());
        }
        let d = self.at(rva, 40)?;
        let base = u32_at(d, 16)?;
        let functions = u32_at(d, 20)? as usize;
        let names = u32_at(d, 24)? as usize;
        if functions > MAX_ENTRIES || names > MAX_ENTRIES {
            return Err("Export table exceeds limit".into());
        }
        let eat = u32_at(d, 28)?;
        let name_table = u32_at(d, 32)?;
        let ord_table = u32_at(d, 36)?;
        let mut aliases: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
        for i in 0..names {
            let index = self.word(plus(ord_table, i * 2)?)? as usize;
            if index >= functions {
                return Err("Export name ordinal outside address table".into());
            }
            let name = self.string(self.dword(plus(name_table, i * 4)?)?)?;
            let group = aliases.entry(index).or_default();
            if group.len() >= 64 {
                return Err("Too many aliases for one export".into());
            }
            group.insert(name);
        }
        let mut result = Vec::new();
        let mut unique_names = BTreeSet::new();
        for group in aliases.values() {
            for name in group {
                if !unique_names.insert(name.clone()) {
                    return Err("Export name refers to multiple ordinals".into());
                }
            }
        }
        for i in 0..functions {
            let address = self.dword(plus(eat, i * 4)?)?;
            let names = aliases.remove(&i).unwrap_or_default();
            if address == 0 {
                if !names.is_empty() {
                    return Err("Named export points to an empty slot".into());
                }
                continue;
            }
            let forwarder = if address >= rva && address < rva + size {
                let target = self.string(address)?;
                if target.len() + 1 > (rva + size - address) as usize {
                    return Err("Forwarder exceeds export directory".into());
                }
                Some(target)
            } else {
                None
            };
            result.push(Export {
                ordinal: base.checked_add(i as u32).ok_or("Ordinal overflow")?,
                names,
                rva: address,
                forwarder,
            });
        }
        Ok(result)
    }
    fn pointer_rva(&self, value: u32, is_rva: bool) -> ParseResult<u32> {
        if is_rva {
            Ok(value)
        } else {
            u32::try_from(
                (value as u64)
                    .checked_sub(self.image_base)
                    .ok_or("Invalid delay import VA")?,
            )
            .map_err(|_| "Delay import VA overflow".into())
        }
    }
    fn imports(&self, delay: bool) -> ParseResult<Vec<Import>> {
        let Some((rva, size)) = self.directory(if delay { 13 } else { 1 })? else {
            return Ok(Vec::new());
        };
        let width = if delay { 32 } else { 20 };
        let mut out = Vec::new();
        let mut terminated = false;
        for i in 0..(size as usize / width).min(MAX_ENTRIES) {
            let d = self.at(plus(rva, i * width)?, width)?;
            if d.iter().all(|x| *x == 0) {
                terminated = true;
                break;
            }
            let (name, thunk, is_rva, fallback) = if delay {
                let attrs = u32_at(d, 0)?;
                if attrs & !1 != 0 {
                    return Err("Unsupported delay import attributes".into());
                }
                (u32_at(d, 4)?, u32_at(d, 16)?, attrs & 1 != 0, 0)
            } else {
                (u32_at(d, 12)?, u32_at(d, 0)?, true, u32_at(d, 16)?)
            };
            let library = self
                .string(self.pointer_rva(name, is_rva)?)?
                .to_ascii_lowercase();
            if out.len() >= MAX_ENTRIES {
                return Err("Import table exceeds limit".into());
            }
            out.push(Import {
                library: library.clone(),
                symbol: ImportSymbol::Library,
                delay,
            });
            let thunk = if thunk == 0 { fallback } else { thunk };
            if thunk == 0 {
                out.push(Import {
                    library,
                    symbol: ImportSymbol::Unresolved("Missing thunk table".into()),
                    delay,
                });
                continue;
            }
            let thunk = self.pointer_rva(thunk, is_rva)?;
            let stride = if self.is_64 { 8 } else { 4 };
            let flag = if self.is_64 { 1u64 << 63 } else { 1u64 << 31 };
            let mut ended = false;
            for j in 0..MAX_ENTRIES {
                let p = self.at(plus(thunk, j * stride)?, stride)?;
                let value = if self.is_64 {
                    u64_at(p, 0)?
                } else {
                    u32_at(p, 0)? as u64
                };
                if value == 0 {
                    ended = true;
                    break;
                }
                if out.len() >= MAX_ENTRIES {
                    return Err("Import table exceeds limit".into());
                }
                let symbol = if value & flag != 0 {
                    ImportSymbol::Ordinal((value & 0xffff) as u16)
                } else {
                    let name = u32::try_from(value)
                        .ok()
                        .and_then(|n| self.pointer_rva(n, is_rva).ok())
                        .and_then(|n| plus(n, 2).ok())
                        .and_then(|n| self.string(n).ok());
                    match name {
                        Some(n) => ImportSymbol::Name(n),
                        None => ImportSymbol::Unresolved(format!("Thunk 0x{value:X}")),
                    }
                };
                out.push(Import {
                    library: library.clone(),
                    symbol,
                    delay,
                });
            }
            if !ended {
                return Err("Unterminated import thunk table".into());
            }
        }
        if !terminated {
            return Err("Unterminated import descriptors".into());
        }
        Ok(out)
    }
}
pub fn parse_bytes(bytes: &[u8], path: &Path) -> Result<Image, AnalysisError> {
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(AnalysisError::TooLarge(MAX_FILE_BYTES / (1024 * 1024)));
    }
    let (reader, architecture, format, is_dll) =
        Reader::new(bytes).map_err(AnalysisError::InvalidPe)?;
    if !is_dll {
        return Err(AnalysisError::NotDll);
    }
    let mut warnings = Vec::new();
    let (exports, exports_complete) = match reader.exports() {
        Ok(v) => (v, true),
        Err(e) => {
            warnings.push(format!("Export analysis incomplete: {e}"));
            (Vec::new(), false)
        }
    };
    let mut imports = Vec::new();
    let mut imports_complete = true;
    for delay in [false, true] {
        match reader.imports(delay) {
            Ok(v) => {
                if v.iter()
                    .any(|i| matches!(i.symbol, ImportSymbol::Unresolved(_)))
                {
                    imports_complete = false;
                    warnings.push("Some import symbols could not be resolved".into());
                }
                imports.extend(v);
            }
            Err(e) => {
                imports_complete = false;
                warnings.push(format!(
                    "{} imports incomplete: {e}",
                    if delay { "Delay" } else { "Normal" }
                ));
            }
        }
    }
    imports.sort();
    imports.dedup();
    let info = FileInfo {
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        path: path.to_string_lossy().into_owned(),
        size: bytes.len() as u64,
        sha256: sha256(bytes),
        architecture,
        pe_format: format,
        is_dll,
        sections: reader.sections,
        headers: reader.pe_headers,
    };
    Ok(Image {
        info,
        exports,
        imports,
        warnings,
        exports_complete,
        imports_complete,
    })
}
#[derive(Debug, Clone, Copy)]
pub enum ReadProgress {
    Reading(u64, u64),
    Parsing,
}
pub fn analyze(path: &Path, cancel: &AtomicBool) -> Result<Image, AnalysisError> {
    analyze_with_progress(path, cancel, |_| {})
}
pub fn analyze_with_progress(
    path: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(ReadProgress),
) -> Result<Image, AnalysisError> {
    let io_error = |source| AnalysisError::Io {
        path: path.display().to_string(),
        source,
    };
    let file = File::open(path).map_err(io_error)?;
    let size = file.metadata().map_err(io_error)?.len();
    if size > MAX_FILE_BYTES {
        return Err(AnalysisError::TooLarge(MAX_FILE_BYTES / (1024 * 1024)));
    }
    let mut input = file.take(MAX_FILE_BYTES + 1);
    let mut data = Vec::new();
    let mut chunk = [0u8; 65536];
    let mut last_step = 0;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(AnalysisError::Cancelled);
        }
        let n = input.read(&mut chunk).map_err(io_error)?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&chunk[..n]);
        let step = (data.len() as u64 * 20)
            .checked_div(size)
            .unwrap_or(0)
            .min(20);
        if step > last_step {
            last_step = step;
            progress(ReadProgress::Reading(data.len() as u64, size));
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(AnalysisError::Cancelled);
    }
    progress(ReadProgress::Parsing);
    parse_bytes(&data, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checked_offsets_reject_overflow() {
        assert!(plus(u32::MAX, 1).is_err());
        assert!(bytes_at(&[1, 2], usize::MAX, 2).is_err());
        assert!(u32_at(&[1, 2], 0).is_err());
    }
}
