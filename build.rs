//! Embeds every baked forge asset (assets/units/<name>.txt + .png) and the shared icon
//! art (assets/icons: painted ability sheets, optional painted items, the HUD chrome)
//! into the binary, so packaged builds need no files next to the executable.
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
            .filter(|p| {
                !p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with('.'))
            })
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

    // assets/icons/{spells,items,ui}/<name>.png as (name, bytes) lists for src/hud/paint.rs
    // (a missing folder is watched through its parent: cargo reruns a build script
    // every time when a watched path does not exist)
    println!("cargo:rerun-if-changed=assets/icons");
    let mut icons = String::new();
    for (konst, dir) in [
        ("SHEETS", "spells"),
        ("ITEM_ART", "items"),
        ("CHROME", "ui"),
    ] {
        let dir = Path::new("assets/icons").join(dir);
        if dir.is_dir() {
            println!("cargo:rerun-if-changed={}", dir.display());
        }
        let mut pngs: Vec<_> = fs::read_dir(&dir)
            .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
            .unwrap_or_default();
        pngs.retain(|p| {
            p.extension().is_some_and(|x| x == "png")
                && !p
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        });
        pngs.sort();
        icons += &format!("const {konst}: &[(&str, &[u8])] = &[\n");
        for png in pngs {
            println!("cargo:rerun-if-changed={}", png.display());
            let name = png.file_stem().unwrap().to_string_lossy().into_owned();
            let png = fs::canonicalize(&png).unwrap();
            icons += &format!("    ({name:?}, include_bytes!({png:?}) as &[u8]),\n");
        }
        icons += "];\n";
    }
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("icons.rs"),
        icons,
    )
    .unwrap();
}
