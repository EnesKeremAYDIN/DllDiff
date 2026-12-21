mod support;
use dlldiff::core::pe_parser::parse_bytes;
use std::path::Path;

#[test]
fn mutated_headers_and_tables_never_panic() {
    let original = support::fixture(0x8664);
    let mut seed = 0x9e3779b9u32;
    for iteration in 0..800 {
        let mut b = original.clone();
        for _ in 0..(iteration % 5 + 1) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let offset = match iteration % 4 {
                0 => (seed as usize) % 0x200,
                1 => support::raw(0x1100) + (seed as usize) % 0x100,
                2 => support::raw(0x1300) + (seed as usize) % 0x1e0,
                _ => (seed as usize) % b.len(),
            };
            b[offset] ^= (seed >> 24) as u8;
        }
        if iteration % 7 == 0 {
            b.truncate((seed as usize) % b.len());
        }
        let outcome = std::panic::catch_unwind(|| parse_bytes(&b, Path::new("mutated.dll")));
        assert!(outcome.is_ok(), "panic at mutation {iteration}");
    }
}
