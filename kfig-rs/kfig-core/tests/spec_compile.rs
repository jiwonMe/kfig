use std::fs;
use std::path::PathBuf;

use kfig_core::build;

fn specs_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../specs")
}

#[test]
fn all_specs_compile() {
    let dir = specs_dir();
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "kfig").unwrap_or(false))
        .collect();
    paths.sort();
    let mut failures = Vec::new();
    for path in &paths {
        let text = fs::read_to_string(path).unwrap();
        if let Err(e) = build(&text) {
            failures.push(format!("{}: {}", path.display(), e.format()));
        }
    }
    assert!(
        failures.is_empty(),
        "compile failures:\n{}",
        failures.join("\n")
    );
}