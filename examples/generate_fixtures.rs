#[path = "../tests/support/mod.rs"]
mod support;
use support::*;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args_os()
        .nth(1)
        .ok_or("Usage: generate_fixtures <output-directory>")?;
    let folder = std::path::Path::new(&folder);
    std::fs::create_dir_all(folder)?;
    let old = fixture(0x8664);
    let mut new = old.clone();
    put32(&mut new, raw(0x1160) + 4, 0x11c0);
    put32(&mut new, raw(0x1160) + 8, 0x11e0);
    put16(&mut new, raw(0x1180) + 2, 1);
    put16(&mut new, raw(0x1180) + 4, 2);
    for (r, s) in [(0x11e0, "Added"), (0x11d0, "OTHER.Next")] {
        let o = raw(r);
        new[o..o + s.len()].copy_from_slice(s.as_bytes());
        new[o + s.len()] = 0;
    }
    std::fs::write(folder.join("old.dll"), old)?;
    std::fs::write(folder.join("new.dll"), new)?;
    Ok(())
}
