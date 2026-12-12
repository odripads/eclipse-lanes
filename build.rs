//! Embeds every baked forge asset (assets/units/<name>.txt + .png) into the binary,
//! so packaged builds need no files next to the executable.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=assets/units");
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("units.rs");
    let mut list = String::from("&[\n");
    if let Ok(dir) = fs::read_dir("assets/units") {
        let mut manifests: Vec<_> = dir
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "txt"))
            // skip macOS AppleDouble files (`._name`) that exFAT volumes sprout
            .filter(|p| !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
            .collect();
        manifests.sort();
        for txt in manifests {
            let png = txt.with_extension("png");
            if !png.exists() {
                continue;
            }
            println!("cargo:rerun-if-changed={}", txt.display());
            println!("cargo:rerun-if-changed={}", png.display());
            let name = txt.file_stem().unwrap().to_string_lossy().into_owned();
            let txt = fs::canonicalize(&txt).unwrap();
            let png = fs::canonicalize(&png).unwrap();
            list += &format!(
                "    ({name:?}, include_str!({txt:?}), include_bytes!({png:?}) as &[u8]),\n"
            );
        }
    }
    list += "]\n";
    fs::write(out, list).unwrap();
}
