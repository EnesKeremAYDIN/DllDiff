#![allow(dead_code)]
// Minimal PE image built from scratch. It contains no executable code.
pub fn put16(b: &mut [u8], o: usize, n: u16) {
    b[o..o + 2].copy_from_slice(&n.to_le_bytes());
}
pub fn put32(b: &mut [u8], o: usize, n: u32) {
    b[o..o + 4].copy_from_slice(&n.to_le_bytes());
}
pub fn put64(b: &mut [u8], o: usize, n: u64) {
    b[o..o + 8].copy_from_slice(&n.to_le_bytes());
}
pub fn raw(rva: u32) -> usize {
    0x200 + (rva - 0x1000) as usize
}
fn string(b: &mut [u8], rva: u32, s: &str) {
    let o = raw(rva);
    b[o..o + s.len()].copy_from_slice(s.as_bytes());
    b[o + s.len()] = 0;
}
pub fn fixture(machine: u16) -> Vec<u8> {
    let wide = machine != 0x14c;
    let mut b = vec![0u8; 0x1200];
    b[0..2].copy_from_slice(b"MZ");
    put32(&mut b, 0x3c, 0x80);
    b[0x80..0x84].copy_from_slice(b"PE\0\0");
    put16(&mut b, 0x84, machine);
    put16(&mut b, 0x86, 1);
    let opt_len = if wide { 0xf0 } else { 0xe0 };
    put16(&mut b, 0x94, opt_len);
    put16(&mut b, 0x96, 0x2002);
    let opt = 0x98;
    put16(&mut b, opt, if wide { 0x20b } else { 0x10b });
    if wide {
        put64(&mut b, opt + 24, 0x180000000);
    } else {
        put32(&mut b, opt + 28, 0x10000000);
    }
    put32(&mut b, opt + 32, 0x1000);
    put32(&mut b, opt + 36, 0x200);
    put32(&mut b, opt + 56, 0x2000);
    put32(&mut b, opt + 60, 0x200);
    let dirs = opt + if wide { 112 } else { 96 };
    put32(&mut b, dirs - 4, 16);
    for (index, rva, size) in [(0, 0x1100, 0x100), (1, 0x1300, 40), (13, 0x1400, 64)] {
        put32(&mut b, dirs + index * 8, rva);
        put32(&mut b, dirs + index * 8 + 4, size);
    }
    let sec = opt + opt_len as usize;
    b[sec..sec + 5].copy_from_slice(b".test");
    put32(&mut b, sec + 8, 0x1000);
    put32(&mut b, sec + 12, 0x1000);
    put32(&mut b, sec + 16, 0x1000);
    put32(&mut b, sec + 20, 0x200);
    put32(&mut b, sec + 36, 0x40000040);
    let e = raw(0x1100);
    for (offset, value) in [
        (16, 5),
        (20, 3),
        (24, 3),
        (28, 0x1140),
        (32, 0x1160),
        (36, 0x1180),
    ] {
        put32(&mut b, e + offset, value);
    }
    for (i, v) in [0x1800, 0x11d0, 0x1810].into_iter().enumerate() {
        put32(&mut b, raw(0x1140) + i * 4, v);
    }
    for (i, v) in [0x11a0, 0x11b0, 0x11c0].into_iter().enumerate() {
        put32(&mut b, raw(0x1160) + i * 4, v);
    }
    for (i, v) in [0, 0, 1].into_iter().enumerate() {
        put16(&mut b, raw(0x1180) + i * 2, v);
    }
    for (r, s) in [
        (0x11a0, "Alpha"),
        (0x11b0, "Alias"),
        (0x11c0, "Forward"),
        (0x11d0, "OTHER.Func"),
        (0x1360, "KERNEL32.dll"),
        (0x13c2, "CreateFileW"),
        (0x1460, "USER32.dll"),
        (0x14c2, "MessageBoxW"),
    ] {
        string(&mut b, r, s);
    }
    let i = raw(0x1300);
    put32(&mut b, i, 0x1380);
    put32(&mut b, i + 12, 0x1360);
    put32(&mut b, i + 16, 0x1380);
    let d = raw(0x1400);
    put32(&mut b, d, 1);
    put32(&mut b, d + 4, 0x1460);
    put32(&mut b, d + 12, 0x1480);
    put32(&mut b, d + 16, 0x1480);
    if wide {
        put64(&mut b, raw(0x1380), 0x13c0);
        put64(&mut b, raw(0x1380) + 8, 0x8000000000000011);
        put64(&mut b, raw(0x1480), 0x14c0);
    } else {
        put32(&mut b, raw(0x1380), 0x13c0);
        put32(&mut b, raw(0x1380) + 4, 0x80000011);
        put32(&mut b, raw(0x1480), 0x14c0);
    }
    b
}
