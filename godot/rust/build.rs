//! Fingerprints the simulation's sources for `SimBridge::build_id`: online peers
//! play together only when their sims are built from the same code (the lockstep
//! sim must step identically on every peer). The fingerprint hashes file contents
//! only, so a macOS and a Windows build of one commit agree.
use std::path::{Path, PathBuf};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        // macOS writes ._ AppleDouble files on exFAT drives: not sources
        if name.starts_with("._") || name.starts_with('.') {
            continue;
        }
        if p.is_dir() {
            sources(&p, out);
        } else if name.ends_with(".rs") {
            out.push(p);
        }
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sim = root.join("../../src");
    let mut files = vec![];
    sources(&sim, &mut files);
    // the bridge decides how client arguments become commands
    files.push(root.join("src/bridge.rs"));
    files.sort();
    // FNV-1a over each file's path (relative to its tree) and bytes, line endings
    // normalised so a checkout with CRLF endings still agrees
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut eat = |b: &[u8]| {
        for &x in b {
            h ^= x as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
    };
    for f in &files {
        let name = f
            .strip_prefix(&sim)
            .or_else(|_| f.strip_prefix(root))
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        eat(name.as_bytes());
        let text = std::fs::read(f).unwrap_or_default();
        let text: Vec<u8> = text.into_iter().filter(|&b| b != b'\r').collect();
        eat(&text);
        println!("cargo:rerun-if-changed={}", f.display());
    }
    println!("cargo:rerun-if-changed={}", sim.display());
    println!("cargo:rustc-env=ECLIPSE_SIM_HASH={:016x}", h);
}
