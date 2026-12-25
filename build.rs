//! Gives the Windows program its icon. The linker takes a compiled resource file as it is, so this
//! only has to repack `assets/icon.ico` into one.

use std::path::Path;
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let is = |k: &str, v: &str| env::var(k).is_ok_and(|x| x == v);
    if !is("CARGO_CFG_TARGET_OS", "windows") || !is("CARGO_CFG_TARGET_ENV", "msvc") {
        return;
    }
    let ico = fs::read("assets/icon.ico").expect("assets/icon.ico is missing");
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("icon.res");
    fs::write(&out, resources(&ico)).expect("could not write the resource file");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

/// One entry of a resource file: a header, the data, and padding to four bytes.
fn entry(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for x in [0xffff, kind, 0xffff, id] {
        out.extend(x.to_le_bytes());
    }
    // Version, flags (moveable, discardable), language neutral, version, characteristics.
    out.extend([0, 0, 0, 0, 0x30, 0x10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}

fn resources(ico: &[u8]) -> Vec<u8> {
    const ICON: u16 = 3;
    const GROUP: u16 = 14;
    // Every resource file starts with an empty entry.
    let mut out = Vec::new();
    out.extend(0u32.to_le_bytes());
    out.extend(32u32.to_le_bytes());
    out.extend([0xff, 0xff, 0, 0, 0xff, 0xff, 0, 0]);
    out.extend([0; 16]);

    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut group = ico[..6].to_vec();
    for i in 0..count {
        let e = &ico[6 + 16 * i as usize..][..16];
        let word = |at: usize| u32::from_le_bytes(e[at..at + 4].try_into().unwrap()) as usize;
        let (len, at) = (word(8), word(12));
        entry(&mut out, ICON, i + 1, &ico[at..at + len]);
        // The same as in the icon file, except that it points at an entry instead of a place.
        group.extend(&e[..12]);
        group.extend((i + 1).to_le_bytes());
    }
    entry(&mut out, GROUP, 1, &group);
    out
}