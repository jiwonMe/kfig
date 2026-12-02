use std::fs;
use std::path::PathBuf;

use kfig_core::build;

fn specs_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../specs")
}

/// Full Python parity (25/25). Slow: multi-start LM on every hand port (~minutes).
#[test]
#[ignore = "run with `cargo test -p kfig-core --test spec_solve -- --ignored --nocapture`"]
fn all_specs_compile_and_solve() {
    let dir = specs_dir();
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "kfig").unwrap_or(false))
        .collect();
    paths.sort();
    let mut failures = Vec::new();
    let n_specs = paths.len();
    for path in &paths {
        let text = fs::read_to_string(path).unwrap();
        match build(&text) {
            Ok(panels) => {
                for p in panels {
                    if let Err(e) = p.borrow_mut().solve(30, 0) {
                        failures.push(format!("{}: solve: {}", path.display(), e.format()));
                    }
                }
            }
            Err(e) => failures.push(format!("{}: compile: {}", path.display(), e.format())),
        }
    }
    // Parity target: all 25 hand specs (Python test_spec_compiles). Track progress.
    eprintln!("specs solved: {}/{}", n_specs - failures.len(), n_specs);
    if !failures.is_empty() {
        panic!("{} spec(s) failed:\n{}", failures.len(), failures.join("\n"));
    }
}