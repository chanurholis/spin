//! Lists the desktop app's Fluent files for `i18n.rs`, as its own build.rs does.

use std::path::Path;

fn main() {
    let dir = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../locales").canonicalize().expect("the repository's locales folder");
    println!("cargo:rerun-if-changed={}", dir.display());
    let entries = |dir: &Path| {
        let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
        paths.sort();
        paths
    };
    let mut out = String::from("&[\n");
    for lang in entries(&dir).into_iter().filter(|p| p.is_dir()) {
        println!("cargo:rerun-if-changed={}", lang.display());
        out += &format!("    ({:?}, &[\n", lang.file_name().unwrap().to_string_lossy());
        for file in entries(&lang).into_iter().filter(|p| p.extension().is_some_and(|x| x == "ftl")) {
            println!("cargo:rerun-if-changed={}", file.display());
            out += &format!("        include_str!({:?}),\n", file.display().to_string());
        }
        out += "    ]),\n";
    }
    out += "]\n";
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("locales.rs"), out).unwrap();
}
