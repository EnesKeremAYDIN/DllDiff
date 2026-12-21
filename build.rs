// Embed a standard Windows icon resource without requiring the Windows SDK resource compiler.
use std::{env, fs, path::PathBuf};
fn u16le(b: &mut Vec<u8>, v: u16) {
    b.extend(v.to_le_bytes());
}
fn u32le(b: &mut Vec<u8>, v: u32) {
    b.extend(v.to_le_bytes());
}
fn resource(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    u32le(out, data.len() as u32);
    u32le(out, 32);
    u16le(out, 0xffff);
    u16le(out, kind);
    u16le(out, 0xffff);
    u16le(out, id);
    u32le(out, 0);
    u16le(out, 0x1030);
    u16le(out, 0x409);
    u32le(out, 0);
    u32le(out, 0);
    out.extend(data);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }
    let ico = fs::read("assets/icon.ico").expect("read icon");
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut res = Vec::new();
    // Required null resource header.
    u32le(&mut res, 0);
    u32le(&mut res, 32);
    for _ in 0..6 {
        u32le(&mut res, 0);
    }
    let mut group = Vec::new();
    u16le(&mut group, 0);
    u16le(&mut group, 1);
    u16le(&mut group, count as u16);
    for i in 0..count {
        let e = &ico[6 + i * 16..22 + i * 16];
        let len = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
        let off = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
        resource(&mut res, 3, (i + 1) as u16, &ico[off..off + len]);
        group.extend(&e[..12]);
        u16le(&mut group, (i + 1) as u16);
    }
    resource(&mut res, 14, 1, &group);
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("icon.res");
    fs::write(&path, res).unwrap();
    println!("cargo:rustc-link-arg-bin=dlldiff={}", path.display());
}
