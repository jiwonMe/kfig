use std::fs;
use std::path::PathBuf;

use kfig_core::build;

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

#[test]
fn all_examples_compile_and_solve() {
    let dir = examples_dir();
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "kfig").unwrap_or(false))
        .collect();
    paths.sort();
    for path in &paths {
        let name = path.file_name().unwrap().to_str().unwrap();
        if name.contains("2026-june") {
            continue; // heavy meet residuals; covered by release binary smoke
        }
        let text = fs::read_to_string(path).unwrap();
        let panels = build(&text).expect("compile");
        for mut p in panels {
            p.borrow_mut()
                .solve(12, 0)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }
}